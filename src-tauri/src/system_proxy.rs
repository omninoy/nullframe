//! The proxy the operating system hands NullFrame's own HTTP clients.
//!
//! reqwest is built with `system-proxy`, so every client that does not call
//! `no_proxy()` sends its requests through whatever proxy the environment or,
//! on Windows, the WinINet settings name. A proxy left behind by an uninstalled
//! VPN or debugging tool therefore breaks NullFrame's own downloads, and the user
//! sees a transfer that never starts (issue #625). This module reads the same
//! settings so a failed request can say which proxy it went through.

/// The proxy used for `https` requests, as `host:port` or a URL. `None` when
/// requests go out directly.
pub fn https_proxy() -> Option<String> {
  env_https_proxy(|name| std::env::var(name).ok()).or_else(platform_https_proxy)
}

/// The error a caller returns when a request that went through `proxy` could
/// not connect. The frontend turns it into a sentence that names the proxy.
pub fn unreachable_error(proxy: &str) -> String {
  serde_json::json!({
    "code": "SYSTEM_PROXY_UNREACHABLE",
    "params": { "proxy": proxy }
  })
  .to_string()
}

/// The coded error for a failed request, when the failure is the connection
/// itself and a proxy carried it: NullFrame's own proxy when one is set
/// (`app_proxy`), which replaces the system proxy, else the system proxy for
/// the request's scheme. `None` for any other failure, which the caller
/// reports as before — including a request that never went through a proxy
/// because its host is loopback or listed in `NO_PROXY`, even with a proxy
/// set (the caller may also have built its client `no_proxy()`, as the
/// rotation request does, which this cannot see).
pub fn explain(error: &reqwest::Error, url: &str) -> Option<String> {
  if !(error.is_connect() || error.is_timeout()) {
    return None;
  }
  if bypasses_proxy(url) {
    return None;
  }
  if let Some(proxy) = crate::app_proxy::current() {
    return Some(crate::app_proxy::unreachable_error(&proxy));
  }
  proxy_for(url).map(|proxy| unreachable_error(&proxy))
}

fn proxy_for(url: &str) -> Option<String> {
  let scheme = url::Url::parse(url)
    .map(|parsed| parsed.scheme().to_string())
    .unwrap_or_default();
  if scheme == "https" {
    https_proxy()
  } else {
    env_proxy_for_scheme(|name| std::env::var(name).ok(), &scheme)
  }
}

/// Whether a request to `url` goes direct: a loopback host, or one the
/// `NO_PROXY` variables list. reqwest reads the same variables, so such a
/// failure was never the proxy's.
fn bypasses_proxy(url: &str) -> bool {
  let Ok(parsed) = url::Url::parse(url) else {
    return false;
  };
  let Some(host) = parsed.host_str() else {
    return false;
  };
  is_loopback_host(host) || no_proxy_matches(|name| std::env::var(name).ok(), host)
}

fn is_loopback_host(host: &str) -> bool {
  // `host_str` may keep the brackets of an IPv6 literal; a zone id never
  // makes a loopback address leave the machine.
  let host = host
    .trim_end_matches('.')
    .trim_start_matches('[')
    .trim_end_matches(']');
  let host = host.split('%').next().unwrap_or(host);
  host.eq_ignore_ascii_case("localhost")
    || host
      .parse::<std::net::IpAddr>()
      .is_ok_and(|ip| ip.is_loopback())
}

fn no_proxy_matches(read: impl Fn(&str) -> Option<String>, host: &str) -> bool {
  let host = host.trim_end_matches('.').to_lowercase();
  for value in ["NO_PROXY", "no_proxy"].into_iter().filter_map(read) {
    for raw in value.split(',') {
      let entry = raw.trim().trim_end_matches('.').to_lowercase();
      if entry == "*" {
        return true;
      }
      let entry = entry.strip_prefix('.').unwrap_or(&entry);
      // An entry may carry a port (`host:port`); IPv6 literals keep theirs.
      let entry = match entry.rsplit_once(':') {
        Some((host_part, port))
          if !host_part.is_empty()
            && !host_part.contains(':')
            && port.chars().all(|c| c.is_ascii_digit())
            && !port.is_empty() =>
        {
          host_part
        }
        _ => entry,
      };
      if !entry.is_empty() && (host == entry || host.ends_with(&format!(".{entry}"))) {
        return true;
      }
    }
  }
  false
}

/// Whether `message` is the error `explain` builds. Retrying that one only
/// repeats the wait, because the setting stays wrong until the user changes
/// it.
pub fn is_unreachable_error(message: &str) -> bool {
  message.contains("\"SYSTEM_PROXY_UNREACHABLE\"") || message.contains("\"APP_PROXY_UNREACHABLE\"")
}

/// The variables reqwest reads, in the order it reads them.
fn env_https_proxy(read: impl Fn(&str) -> Option<String>) -> Option<String> {
  env_proxy_for_scheme(read, "https")
}

fn env_proxy_for_scheme(read: impl Fn(&str) -> Option<String>, scheme: &str) -> Option<String> {
  let names: &[&str] = match scheme {
    "http" => &["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"],
    _ => &["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"],
  };
  names
    .iter()
    .filter_map(|name| read(name))
    .map(|value| value.trim().to_string())
    .find(|value| !value.is_empty())
}

#[cfg(target_os = "windows")]
fn platform_https_proxy() -> Option<String> {
  use winreg::enums::HKEY_CURRENT_USER;
  use winreg::RegKey;

  let settings = RegKey::predef(HKEY_CURRENT_USER)
    .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
    .ok()?;
  let enabled: u32 = settings.get_value("ProxyEnable").ok()?;
  if enabled == 0 {
    return None;
  }
  let server: String = settings.get_value("ProxyServer").ok()?;
  parse_proxy_server(&server)
}

#[cfg(not(target_os = "windows"))]
fn platform_https_proxy() -> Option<String> {
  None
}

/// Read the WinINet `ProxyServer` value. It is either one `host:port` for
/// every scheme, or a list such as `http=a:80;https=b:443;socks=c:1080`.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn parse_proxy_server(value: &str) -> Option<String> {
  let value = value.trim();
  if value.is_empty() {
    return None;
  }
  if !value.contains('=') {
    return Some(value.to_string());
  }

  let entry = |scheme: &str| {
    value.split(';').find_map(|part| {
      let (name, address) = part.split_once('=')?;
      let address = address.trim();
      (name.trim().eq_ignore_ascii_case(scheme) && !address.is_empty()).then(|| address.to_string())
    })
  };
  entry("https").or_else(|| entry("http"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn https_proxy_variables_win_over_all_proxy() {
    let proxy = env_https_proxy(|name| match name {
      "https_proxy" => Some("http://127.0.0.1:8080".to_string()),
      "ALL_PROXY" => Some("socks5://127.0.0.1:1080".to_string()),
      _ => None,
    });
    assert_eq!(proxy.as_deref(), Some("http://127.0.0.1:8080"));
  }

  #[test]
  fn an_http_request_reads_the_http_variables_first() {
    let proxy = env_proxy_for_scheme(
      |name| match name {
        "HTTP_PROXY" => Some("http://127.0.0.1:3128".to_string()),
        "HTTPS_PROXY" => Some("http://127.0.0.1:8443".to_string()),
        _ => None,
      },
      "http",
    );
    assert_eq!(proxy.as_deref(), Some("http://127.0.0.1:3128"));
  }

  #[test]
  fn loopback_and_no_proxy_hosts_bypass_any_proxy() {
    for url in [
      "http://127.0.0.1:9/rotate",
      "http://127.0.0.2/rotate",
      "http://localhost:9/rotate",
      "http://[::1]:9/rotate",
    ] {
      assert!(bypasses_proxy(url), "{url}");
    }
    let listed = |name: &str| match name {
      "NO_PROXY" => Some("provider.example,other.test:8443".to_string()),
      _ => None,
    };
    assert!(no_proxy_matches(listed, "provider.example"));
    assert!(no_proxy_matches(listed, "api.provider.example"));
    assert!(no_proxy_matches(listed, "other.test"));
    // A port on the entry does not narrow it to that port only: reqwest
    // matches the host, and so does this.
    assert!(!no_proxy_matches(listed, "example.test"));
    assert!(!no_proxy_matches(listed, "notprovider.example"));
    assert!(no_proxy_matches(|_| Some("*".to_string()), "anything.test"));
  }

  #[test]
  fn blank_variables_mean_no_proxy() {
    assert_eq!(env_https_proxy(|_| Some("  ".to_string())), None);
    assert_eq!(env_https_proxy(|_| None), None);
  }

  #[test]
  fn a_single_proxy_server_serves_every_scheme() {
    assert_eq!(
      parse_proxy_server("127.0.0.1:8888").as_deref(),
      Some("127.0.0.1:8888")
    );
  }

  #[test]
  fn a_per_scheme_list_uses_the_https_entry() {
    assert_eq!(
      parse_proxy_server("http=10.0.0.1:80;https=10.0.0.2:443;socks=10.0.0.3:1080").as_deref(),
      Some("10.0.0.2:443")
    );
    assert_eq!(
      parse_proxy_server("HTTP=10.0.0.1:80").as_deref(),
      Some("10.0.0.1:80")
    );
    assert_eq!(parse_proxy_server("socks=10.0.0.3:1080"), None);
    assert_eq!(parse_proxy_server(""), None);
  }

  #[test]
  fn the_unreachable_error_is_recognised() {
    let error = unreachable_error("127.0.0.1:8888");
    assert!(is_unreachable_error(&error));
    assert!(!is_unreachable_error("Download failed after 6 attempts"));
    let parsed: serde_json::Value = serde_json::from_str(&error).unwrap();
    assert_eq!(parsed["params"]["proxy"], "127.0.0.1:8888");
  }
}
