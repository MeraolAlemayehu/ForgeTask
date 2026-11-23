// Date helpers. Calendar dates are 'YYYY-MM-DD' strings in local time; timestamps are UTC ISO strings.

const pad = (n) => String(n).padStart(2, "0");
export const toISO = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
export const fromISO = (s) => {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
};
export const todayISO = () => toISO(new Date());
export const addDays = (d, n) => {
  const x = new Date(d.getFullYear(), d.getMonth(), d.getDate());
  x.setDate(x.getDate() + n);
  return x;
};
export const addDaysISO = (iso, n) => toISO(addDays(fromISO(iso), n));
export const diffDays = (aISO, bISO) => Math.round((fromISO(aISO) - fromISO(bISO)) / 86400000);

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
export const MONTHS_LONG = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
export const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
export const WEEKDAYS_SHORT = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

let dateFormat = "mdy";
export function setDateFormat(f) {
  dateFormat = ["mdy", "dmy", "ymd"].includes(f) ? f : "mdy";
}

/** Formats a calendar date according to the user's date-format setting. */
export function formatDate(iso, { withYear = true } = {}) {
  if (!iso) return "";
  const d = fromISO(iso);
  const y = d.getFullYear();
  const mon = MONTHS[d.getMonth()];
  if (dateFormat === "ymd") return withYear ? iso : iso.slice(5);
  if (dateFormat === "dmy") return `${d.getDate()} ${mon}${withYear ? ` ${y}` : ""}`;
  return `${mon} ${d.getDate()}${withYear ? `, ${y}` : ""}`;
}

/** Same-year dates drop the year. */
export function formatDateShort(iso) {
  if (!iso) return "";
  return formatDate(iso, { withYear: fromISO(iso).getFullYear() !== new Date().getFullYear() });
}

export function formatLongDate(d = new Date()) {
  return `${WEEKDAYS[d.getDay()]}, ${MONTHS_LONG[d.getMonth()]} ${d.getDate()}`;
}

/** Describes a due date relative to today: { text, tone } with tone overdue | today | soon | later | none. */
export function dueInfo(iso, done = false) {
  if (!iso) return { text: "", tone: "none" };
  if (done) return { text: formatDateShort(iso), tone: "none" };
  const n = diffDays(iso, todayISO());
  if (n < -1) return { text: `${-n} days overdue`, tone: "overdue" };
  if (n === -1) return { text: "Yesterday", tone: "overdue" };
  if (n === 0) return { text: "Today", tone: "today" };
  if (n === 1) return { text: "Tomorrow", tone: "soon" };
  if (n < 7) return { text: WEEKDAYS[fromISO(iso).getDay()], tone: "soon" };
  return { text: formatDateShort(iso), tone: "later" };
}

export function formatTimestamp(ts) {
  if (!ts) return "";
  return new Date(ts).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
}

export function timeAgo(ts) {
  const secs = Math.max(0, Math.round((Date.now() - new Date(ts).getTime()) / 1000));
  if (secs < 60) return "just now";
  const mins = Math.round(secs / 60);
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.round(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.round(hours / 24);
  if (days < 7) return `${days}d ago`;
  return formatDateShort(toISO(new Date(ts)));
}

export function greeting(date = new Date()) {
  const h = date.getHours();
  if (h < 5) return "Working late";
  if (h < 12) return "Good morning";
  if (h < 18) return "Good afternoon";
  return "Good evening";
}

/** First day of the week containing `d`; weekStart is 'monday' or 'sunday'. */
export function startOfWeek(d, weekStart = "monday") {
  const offset = weekStart === "monday" ? (d.getDay() + 6) % 7 : d.getDay();
  return addDays(d, -offset);
}
