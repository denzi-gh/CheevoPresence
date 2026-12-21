export function clock(instant: string): string {
  const date = new Date(instant);
  const time = date.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  if (date.toDateString() === new Date().toDateString()) {
    return time;
  }
  return `${date.toLocaleDateString("en", { day: "numeric", month: "short" })}, ${time}`;
}
