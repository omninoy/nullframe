import type { CloudUser, Entitlements } from "@/types";

const DEFAULT_REQUESTS_PER_HOUR = 100;

// Local build: every capability is served locally, so the entitlements
// always read as fully unlocked regardless of any account state.
const LOCAL_ONLY: Entitlements = {
  active: true,
  browserAutomation: true,
  crossOsFingerprints: true,
  cloudBackup: true,
  teamCollaboration: true,
  cookieBot: true,
  remoteInteractive: true,
  remoteControl: true,
  scheduledAutomation: true,
  agent: true,
  // 0 means no profile cap at all: the backend sends a number and the
  // desktop stopped refusing past it.
  profileLimit: 0,
  requestsPerHour: DEFAULT_REQUESTS_PER_HOUR,
  remoteBrowserHours: 9999,
};

/**
 * The user's effective entitlements. Local build: one fully-unlocked set for
 * every account state — there is no plan matrix left to resolve.
 */
export function getEntitlements(
  _user: CloudUser | null | undefined,
): Entitlements {
  return LOCAL_ONLY;
}

/**
 * The plan this account is served under. A team member's own `plan` is
 * `"free"` (the owner pays) while the backend resolves `effectivePlan` to the
 * owner's tier. The login response and an older backend omit the key, and then
 * the row's own plan is the only answer there is. Every "what plan is this?"
 * label or gate goes through here; billing surfaces keep reading `plan`,
 * because a seat has no subscription of its own.
 */
export function effectivePlanOf(user: CloudUser | null | undefined): string {
  return user?.effectivePlan ?? user?.plan ?? "free";
}

/**
 * Whether this user may enrol profiles in Cookie Bot. Local build: always.
 */
/** Recipes on a schedule: always. */
export function canUseScheduledAutomation(
  _user: CloudUser | null | undefined,
): boolean {
  return true;
}

/**
 * Whether the account has the agent rollout flag. Any plan, including free;
 * signed out is never. The UI also needs a Wayfern that supports the engine.
 */
export function hasAgentAccess(_user: CloudUser | null | undefined): boolean {
  return true;
}

export function canUseCookieBot(_user: CloudUser | null | undefined): boolean {
  return true;
}

/**
 * Whether this user may drive this desktop from nullframe.app.
 *
 * The bridge itself does not read this, the server decides who may send work,
 * and a cached entitlement that is a refresh cycle out of date must not be what
 * refuses a customer their own machine. This is what the UI reads to explain
 * WHY a connected desktop cannot be driven.
 */
export function canUseRemoteControl(
  user: CloudUser | null | undefined,
): boolean {
  const entitlements = getEntitlements(user);
  return entitlements.active && entitlements.remoteControl;
}

/**
 * Only a team owner sees per-member attribution. An admin can change team
 * settings but the pooled spend is the owner's bill.
 */
export function isTeamOwner(user: CloudUser | null | undefined): boolean {
  return (
    getEntitlements(user).teamCollaboration &&
    user?.teamRole === "owner" &&
    Boolean(user.teamId)
  );
}

/**
 * A team seat that may open the team's profiles and keep what a session
 * changes, but not change the team's profiles, proxies or groups.
 */
export function isTeamLauncher(user: CloudUser | null | undefined): boolean {
  return Boolean(user?.teamId) && user?.teamRole === "launcher";
}

/** Owners and admins read the team's activity log. The cloud checks again. */
export function canViewTeamActivity(
  user: CloudUser | null | undefined,
): boolean {
  return (
    getEntitlements(user).teamCollaboration &&
    Boolean(user?.teamId) &&
    (user?.teamRole === "owner" || user?.teamRole === "admin")
  );
}
