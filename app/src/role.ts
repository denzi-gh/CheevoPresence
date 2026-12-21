import type { Snapshot } from "./backend";
import { element } from "./dom";

const DEVELOPER_ROLES = ["junior_developer", "developer", "code_reviewer", "moderator"];

export function showRole({ role, dev_mode: developer, status }: Snapshot): void {
  const rejected = status.kind === "ra_failed" && status.error.kind === "invalid_key";
  element("developer").hidden = !developer;
  element("account-role").hidden = !developer || rejected;
  const label = roleLabel(role && DEVELOPER_ROLES.includes(role) ? role : "developer");
  for (const badge of ["developer-role", "account-role"]) {
    element(badge).querySelector(".badge-label")!.textContent = label;
  }
}

function roleLabel(role: string): string {
  return role.replace(/(?:^|_)(.)/g, (_, first: string) => ` ${first.toUpperCase()}`).trim();
}
