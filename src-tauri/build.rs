fn main() {
  println!("cargo::rustc-check-cfg=cfg(mobile)");
  let build_target = std::env::var("TARGET").expect("Cargo must provide TARGET");
  println!("cargo:rustc-env=NULLFRAME_BUILD_TARGET={build_target}");

  // Ensure dist folder exists for tauri::generate_context!() macro
  // This allows running cargo test without building the frontend first
  ensure_dist_folder_exists();

  // Generate tray icon PNG files from SVG (macOS template icon format)
  generate_tray_icons();

  if build_target.ends_with("-apple-darwin") {
    println!("cargo:rustc-link-lib=framework=CoreFoundation");
    println!("cargo:rustc-link-lib=framework=CoreServices");
  }

  // WinFsp's DLL loads at the first call into it, so NullFrame starts on machines
  // that do not have WinFsp (src/ramfs).
  #[cfg(windows)]
  if build_target.contains("windows") {
    winfsp::build::winfsp_link_delayload();
  }

  // Inject build version based on environment variables set by CI
  if let Ok(build_tag) = std::env::var("BUILD_TAG") {
    // Custom BUILD_TAG takes highest priority (used for nightly builds)
    println!("cargo:rustc-env=BUILD_VERSION={build_tag}");
  } else if let Ok(tag_name) = std::env::var("GITHUB_REF_NAME") {
    // This is set by GitHub Actions to the tag name (e.g., "v1.0.0")
    println!("cargo:rustc-env=BUILD_VERSION={tag_name}");
  } else if std::env::var("STABLE_RELEASE").is_ok() {
    // Fallback for stable releases - use CARGO_PKG_VERSION with 'v' prefix
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    println!("cargo:rustc-env=BUILD_VERSION=v{version}");
  } else if let Ok(commit_hash) = std::env::var("GITHUB_SHA") {
    // For nightly builds, use timestamp format or fallback to commit hash
    let short_hash = &commit_hash[0..7.min(commit_hash.len())];
    println!("cargo:rustc-env=BUILD_VERSION=nightly-{short_hash}");
  } else {
    // Development build fallback
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    println!("cargo:rustc-env=BUILD_VERSION=dev-{version}");
  }

  // The sealing password of every build before the per-install vault key.
  // Still compiled in so an update can open the files those builds sealed
  // and re-seal them under the installation's own key (see `src/vault.rs`).
  // It reaches the crate through a file in OUT_DIR rather than a rustc-env
  // line, so the build log never carries it.
  let legacy_vault_password = std::env::var("NULLFRAME_VAULT_PASSWORD")
    .unwrap_or_else(|_| "nullframe-api-vault-password".to_string());
  let out_dir = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR for build scripts");
  std::fs::write(
    std::path::Path::new(&out_dir).join("legacy_vault_password.txt"),
    legacy_vault_password,
  )
  .expect("write the legacy vault password for include_str!");
  println!("cargo:rerun-if-env-changed=NULLFRAME_VAULT_PASSWORD");

  // Tell Cargo to rebuild if the proxy binary source changes
  println!("cargo:rerun-if-changed=src/bin/proxy_server.rs");
  println!("cargo:rerun-if-changed=src/proxy_server.rs");
  println!("cargo:rerun-if-changed=src/proxy_runner.rs");
  println!("cargo:rerun-if-changed=src/proxy_storage.rs");

  // Tell Cargo to rebuild when binaries directory contents change
  // This ensures tauri_build is re-run after sidecar binaries are copied
  println!("cargo:rerun-if-changed=binaries");

  // Only run tauri_build if all external binaries exist
  // This allows building nullframe-proxy sidecar without the other binaries present
  if external_binaries_exist() {
    tauri_build::build();

    // tauri_build embeds the manifest for bin targets only (cargo:rustc-link-arg-bins).
    // Test binaries (including `cargo test --lib`) also need the comctl32 v6 manifest
    // or they crash with STATUS_ENTRYPOINT_NOT_FOUND (0xc0000139). We embed the
    // manifest for all targets, then suppress the duplicate for bins with /MANIFEST:NO
    // (tauri_build's resource-embedded manifest still takes effect for bins).
    if build_target.contains("windows") && build_target.contains("msvc") {
      embed_windows_manifest();
      println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
    }
  } else {
    println!("cargo:warning=Skipping tauri_build: external binaries not found. This is expected when building sidecar binaries.");

    if build_target.contains("windows") && build_target.contains("msvc") {
      embed_windows_manifest();
    }
  }
}

fn external_binaries_exist() -> bool {
  use std::env;
  use std::path::PathBuf;

  let manifest_dir = match env::var("CARGO_MANIFEST_DIR") {
    Ok(dir) => dir,
    Err(_) => return false,
  };

  let target = match env::var("TARGET") {
    Ok(t) => t,
    Err(_) => return false,
  };

  let binaries_dir = PathBuf::from(&manifest_dir).join("binaries");

  // Must match tauri.conf.json externalBin. nullframe-proxy is a cargo bin of this
  // crate, which the bundler packages on its own.
  let xray_name = if target.contains("windows") {
    format!("xray-{}.exe", target)
  } else {
    format!("xray-{}", target)
  };

  binaries_dir.join(&xray_name).exists()
}

fn ensure_dist_folder_exists() {
  use std::fs;
  use std::path::PathBuf;

  let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
  let dist_dir = PathBuf::from(&manifest_dir).join("..").join("dist");

  if !dist_dir.exists() {
    fs::create_dir_all(&dist_dir).expect("Failed to create dist directory");
    let index_path = dist_dir.join("index.html");
    fs::write(
      &index_path,
      "<!DOCTYPE html><html><head></head><body></body></html>",
    )
    .expect("Failed to create stub index.html");
    println!(
      "cargo:warning=Created stub dist folder for compilation. Run 'pnpm build' for full frontend."
    );
  }

  println!("cargo:rerun-if-changed=../dist");
}

fn embed_windows_manifest() {
  use std::path::PathBuf;

  let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
  let manifest_path = PathBuf::from(&manifest_dir).join("app.manifest");

  if !manifest_path.exists() {
    println!("cargo:warning=app.manifest not found, skipping manifest embedding");
    return;
  }

  // Use the path directly (avoid canonicalize which adds \\?\ prefix that mt.exe rejects)
  let manifest_str = manifest_path.to_str().unwrap().replace('/', "\\");
  println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
  println!("cargo:rustc-link-arg=/MANIFESTINPUT:{manifest_str}");
  println!("cargo:rerun-if-changed=app.manifest");
}

fn generate_tray_icons() {
  use resvg::tiny_skia::{Pixmap, Transform};
  use resvg::usvg::{Options, Tree};
  use std::fs;
  use std::path::PathBuf;

  let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
  let icons_dir = PathBuf::from(&manifest_dir).join("icons");
  let svg_path = icons_dir.join("tray-icon.svg");

  println!("cargo:rerun-if-changed=icons/tray-icon.svg");

  if !svg_path.exists() {
    println!("cargo:warning=tray-icon.svg not found, skipping tray icon generation");
    return;
  }

  let svg_data = fs::read(&svg_path).expect("Failed to read tray-icon.svg");
  let tree = Tree::from_data(&svg_data, &Options::default()).expect("Failed to parse SVG");

  let render = |size: u32| {
    let mut pixmap = Pixmap::new(size, size).expect("Failed to create pixmap");
    let svg_size = tree.size();
    let scale = size as f32 / svg_size.width().max(svg_size.height());
    resvg::render(
      &tree,
      Transform::from_scale(scale, scale),
      &mut pixmap.as_mut(),
    );
    pixmap
  };

  // 22x22 is the standard macOS menu bar size, 44x44 its retina (@2x).
  for (size, filename) in [(22u32, "tray-icon-22.png"), (44, "tray-icon-44.png")] {
    let mut pixmap = render(size);
    // A template icon: black with the alpha the strokes have, so macOS can
    // invert it for a light or a dark menu bar.
    for pixel in pixmap.data_mut().as_chunks_mut::<4>().0 {
      pixel[0] = 0;
      pixel[1] = 0;
      pixel[2] = 0;
    }
    pixmap
      .save_png(icons_dir.join(filename))
      .expect("Failed to save tray icon PNG");
  }

  // Windows only fills by alpha, so it wants the plain glyph.
  render(44)
    .save_png(icons_dir.join("tray-icon-win-44.png"))
    .expect("Failed to save Windows tray icon PNG");

  // Linux panels draw the pixmap as it is, so the plain black glyph vanishes on
  // a dark bar. Draw the glyph once more in light grey, a couple of pixels off
  // in every direction, under the dark original: the strokes get a light halo
  // on a dark panel and keep a dark core on a light one.
  let glyph = render(44);
  // The halo is the glyph recoloured light grey, drawn a couple of pixels
  // off in every direction. Only the drawn strokes carry alpha; painting
  // the whole canvas first would leave a solid panel behind the glyph.
  let mut halo_grey = glyph.clone();
  for pixel in halo_grey.data_mut().as_chunks_mut::<4>().0 {
    pixel[0] = 200;
    pixel[1] = 200;
    pixel[2] = 200;
  }
  let mut halo = resvg::tiny_skia::Pixmap::new(44, 44).expect("Failed to create pixmap");
  for (x, y) in [
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
    (-2, 0),
    (2, 0),
    (0, -2),
    (0, 2),
  ] {
    blit(&mut halo, &halo_grey, x, y);
  }
  blit(&mut halo, &glyph, 0, 0);
  halo
    .save_png(icons_dir.join("tray-icon-linux-44.png"))
    .expect("Failed to save Linux tray icon PNG");
}

/// Draws `src` over `dst` at an offset, source-over.
fn blit(dst: &mut resvg::tiny_skia::Pixmap, src: &resvg::tiny_skia::Pixmap, dx: i32, dy: i32) {
  let width = dst.width() as i32;
  let height = dst.height() as i32;
  let src_data = src.data().to_vec();
  for y in 0..height {
    for x in 0..width {
      let (sx, sy) = (x - dx, y - dy);
      if sx < 0 || sy < 0 || sx >= width || sy >= height {
        continue;
      }
      let s = ((sy * width + sx) * 4) as usize;
      let d = ((y * width + x) * 4) as usize;
      let alpha = src_data[s + 3] as u32;
      if alpha == 0 {
        continue;
      }
      let out = dst.data_mut();
      for channel in 0..3 {
        let under = out[d + channel] as u32 * (255 - alpha) / 255;
        let over = src_data[s + channel] as u32 * alpha / 255;
        out[d + channel] = (under + over).min(255) as u8;
      }
      let keep = out[d + 3] as u32 * (255 - alpha) / 255;
      out[d + 3] = (alpha + keep).min(255) as u8;
    }
  }
}
