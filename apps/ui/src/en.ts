export const states = {
  idle: "Ready",
  running: "Running",
  review: "Needs approval",
  paused: "Paused",
  limit: "Limit reached",
  blocked: "Blocked",
  denied: "Denied",
  error: "Stopped",
  done: "Complete",
};
export const appNames = ["Browser", "Notes", "Files", "Mail", "Settings"] as const;
export const events: Record<string, string> = {
  start: "Started",
  verified: "Verified",
  policy: "Safety",
  approve: "Approved",
  edit: "Review",
  denied: "Denied",
  budget: "Budget",
  blocked: "Blocked",
  done: "Finished",
  error: "Error",
  resume: "Resume",
  paused: "Pause",
  warning: "Usage",
};
