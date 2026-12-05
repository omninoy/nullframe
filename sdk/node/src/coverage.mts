/**
 * Which app operation each client method wraps.
 *
 * This table is the SDK's half of a two-sided check. `sdk/api-paths.json` holds
 * every operation the desktop app publishes, generated from
 * `src-tauri/src/api_server.rs`. The test suite asserts the two agree exactly
 * in both directions, so:
 *
 * - an endpoint added to the app fails the SDK tests until it is wrapped here,
 *   or listed in `OMITTED` with a reason, and
 * - an entry here that the app no longer publishes fails too.
 *
 * The same table is mirrored in the Python package, and the same snapshot
 * proves it.
 */

/** `"<VERB> <path template>"`, exactly as the app publishes it. */
export type OperationKey = string;

/** Operation to the name of the `NullFrameClient` method that calls it. */
export const OPERATIONS: ReadonlyMap<OperationKey, string> = new Map([
  ["POST /v1/browsers/download", "downloadBrowser"],
  ["GET /v1/browsers/{browser}/versions", "listBrowserVersions"],
  ["GET /v1/browsers/{browser}/versions/{version}/downloaded", "isBrowserDownloaded"],
  ["GET /v1/cookie-bot/conflicts", "getCookieBotConflicts"],
  ["GET /v1/cookie-bot/presets", "listCookieBotPresets"],
  ["GET /v1/cookie-bot/runs", "listCookieBotRuns"],
  ["POST /v1/cookie-bot/runs", "startCookieBotRun"],
  ["DELETE /v1/cookie-bot/runs/{run_id}", "cancelCookieBotRun"],
  ["GET /v1/cookie-bot/schedules", "listCookieBotSchedules"],
  ["DELETE /v1/cookie-bot/schedules/{profile_id}", "deleteCookieBotSchedule"],
  ["GET /v1/cookie-bot/schedules/{profile_id}", "getCookieBotSchedule"],
  ["PUT /v1/cookie-bot/schedules/{profile_id}", "setCookieBotSchedule"],
  ["GET /v1/cookie-bot/usage", "getCookieBotUsage"],
  ["GET /v1/extension-groups", "listExtensionGroups"],
  ["POST /v1/extension-groups", "createExtensionGroup"],
  ["DELETE /v1/extension-groups/{id}", "deleteExtensionGroup"],
  ["GET /v1/extension-groups/{id}", "getExtensionGroup"],
  ["PUT /v1/extension-groups/{id}", "updateExtensionGroup"],
  ["DELETE /v1/extension-groups/{id}/extensions/{extension_id}", "removeExtensionFromGroup"],
  ["POST /v1/extension-groups/{id}/extensions/{extension_id}", "addExtensionToGroup"],
  ["GET /v1/extensions", "listExtensions"],
  ["POST /v1/extensions", "createExtension"],
  ["DELETE /v1/extensions/{id}", "deleteExtension"],
  ["GET /v1/extensions/{id}", "getExtension"],
  ["PUT /v1/extensions/{id}", "updateExtension"],
  ["GET /v1/groups", "listGroups"],
  ["POST /v1/groups", "createGroup"],
  ["DELETE /v1/groups/{id}", "deleteGroup"],
  ["GET /v1/groups/{id}", "getGroup"],
  ["PUT /v1/groups/{id}", "updateGroup"],
  ["GET /v1/profiles", "listProfiles"],
  ["POST /v1/profiles", "createProfile"],
  ["POST /v1/profiles/batch/run", "batchRunProfiles"],
  ["POST /v1/profiles/batch/stop", "batchStopProfiles"],
  ["POST /v1/profiles/bulk-edit", "bulkEditProfiles"],
  ["GET /v1/profiles/capabilities", "getProfileCapabilities"],
  ["POST /v1/profiles/capabilities", "checkProfileCapabilities"],
  ["POST /v1/profiles/distribute-proxies", "distributeProxies"],
  ["POST /v1/profiles/import", "importProfiles"],
  ["GET /v1/profiles/import/detect", "detectImportProfiles"],
  ["DELETE /v1/profiles/{id}", "deleteProfile"],
  ["GET /v1/profiles/{id}", "getProfile"],
  ["POST /v1/profiles/{id}/device", "generateProfileDevice"],
  ["GET /v1/profiles/{id}/fingerprint", "getProfileFingerprint"],
  ["PUT /v1/profiles/{id}", "updateProfile"],
  ["POST /v1/profiles/{id}/agent/click", "agentClick"],
  ["GET /v1/profiles/{id}/agent/dialog", "agentDialog"],
  ["POST /v1/profiles/{id}/agent/extract", "agentExtract"],
  ["POST /v1/profiles/{id}/agent/handle-dialog", "agentHandleDialog"],
  ["POST /v1/profiles/{id}/agent/hold", "agentHold"],
  ["POST /v1/profiles/{id}/agent/perceive", "agentPerceive"],
  ["POST /v1/profiles/{id}/agent/pick", "agentPick"],
  ["POST /v1/profiles/{id}/agent/resolve-locator", "agentResolveLocator"],
  ["POST /v1/profiles/{id}/agent/type", "agentType"],
  ["POST /v1/profiles/{id}/cloud-sync", "setProfileCloudSync"],
  ["POST /v1/profiles/{id}/cookies/import", "importProfileCookies"],
  ["POST /v1/profiles/{id}/kill", "killProfile"],
  ["POST /v1/profiles/{id}/open-url", "openUrl"],
  ["POST /v1/profiles/{id}/run", "runProfile"],
  ["POST /v1/profiles/{id}/run-remote", "runProfileRemote"],
  ["GET /v1/profiles/{id}/state", "getProfileState"],
  ["GET /v1/profiles/{id}/storage-state", "exportStorageState"],
  ["POST /v1/profiles/{id}/storage-state", "importStorageState"],
  ["GET /v1/profiles/{id}/tabs", "listTabs"],
  ["POST /v1/profiles/{id}/tabs", "openTab"],
  ["DELETE /v1/profiles/{id}/tabs/{tab_id}", "closeTab"],
  ["POST /v1/profiles/{id}/tabs/{tab_id}/select", "selectTab"],
  ["GET /v1/profiles/{id}/traffic", "getProfileTraffic"],
  ["DELETE /v1/profiles/{id}/traffic", "clearProfileTraffic"],
  ["GET /v1/proxies", "listProxies"],
  ["POST /v1/proxies", "createProxy"],
  ["POST /v1/proxies/import", "importProxies"],
  ["DELETE /v1/proxies/{id}", "deleteProxy"],
  ["GET /v1/proxies/{id}", "getProxy"],
  ["POST /v1/proxies/{id}", "checkProxy"],
  ["PUT /v1/proxies/{id}", "updateProxy"],
  ["POST /v1/proxies/{id}/rotate", "rotateProxy"],
  ["GET /v1/proxy-chains", "listProxyChains"],
  ["POST /v1/proxy-chains/{id}/check", "checkProxyChain"],
  ["GET /v1/remote-hours", "getRemoteHours"],
  ["GET /v1/remote-sessions", "listRemoteSessions"],
  ["DELETE /v1/remote-sessions/{id}", "stopRemoteSession"],
  ["GET /v1/remote-sessions/{id}", "getRemoteSession"],
  ["GET /v1/statuses", "listStatuses"],
  ["POST /v1/statuses", "createStatus"],
  ["DELETE /v1/statuses/{id}", "deleteStatus"],
  ["PUT /v1/statuses/{id}", "updateStatus"],
  ["GET /v1/tags", "listTags"],
  ["GET /v1/templates", "listTemplates"],
  ["POST /v1/templates", "createTemplate"],
  ["DELETE /v1/templates/{id}", "deleteTemplate"],
  ["PUT /v1/templates/{id}", "updateTemplate"],
  ["POST /v1/templates/{id}/profiles", "createProfilesFromTemplate"],
  ["GET /v1/traffic", "listTraffic"],
  ["DELETE /v1/traffic", "clearTraffic"],
  ["DELETE /v1/trash", "emptyTrash"],
  ["GET /v1/trash/entities", "listTrashedEntities"],
  ["POST /v1/trash/entities", "trashEntity"],
  ["DELETE /v1/trash/entities/{kind}/{id}", "purgeTrashedEntity"],
  ["POST /v1/trash/entities/{kind}/{id}/restore", "restoreTrashedEntity"],
  ["GET /v1/trash/profiles", "listTrashedProfiles"],
  ["DELETE /v1/trash/profiles/{id}", "purgeTrashedProfile"],
  ["POST /v1/trash/profiles/{id}/restore", "restoreTrashedProfile"],
  ["GET /v1/vpns", "listVpns"],
  ["POST /v1/vpns", "createVpn"],
  ["POST /v1/vpns/import", "importVpn"],
  ["DELETE /v1/vpns/{id}", "deleteVpn"],
  ["GET /v1/vpns/{id}", "getVpn"],
  ["PUT /v1/vpns/{id}", "updateVpn"],
  ["POST /v1/vpns/{id}/check", "checkVpn"],
  ["GET /v1/vpns/{id}/export", "exportVpn"],
  ["POST /v1/vpn-subscriptions/nodes/{node_id}/check", "checkVpnNode"],
  ["POST /v1/vpn-subscriptions/{id}/check", "checkVpnSubscription"],
]);

/** Operations this SDK deliberately does not call, and why. */
export const OMITTED: ReadonlyMap<OperationKey, string> = new Map([
  [
    "GET /v1/remote-sessions/{id}/cdp",
    "A WebSocket upgrade, not a request. fetch() cannot speak it, and bundling a " +
      "websocket implementation would end this package's zero-dependency promise for " +
      "one endpoint. NullFrameClient.remoteSessionCdpUrl() builds the ws:// address so a " +
      "websocket library of the caller's choosing can connect, sending the same " +
      "Authorization: Bearer header on the handshake.",
  ],
]);
