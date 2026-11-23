// Small DOM toolkit: element builder, modals, toasts, confirm dialog, tooltips.
import { icon } from "./icons.js";

const NS = "http://www.w3.org/2000/svg";

/** Hyperscript-style element builder. Text children are inserted as text nodes (never HTML). */
export function h(tag, props, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k === "class") el.className = v;
    else if (k === "style" && typeof v === "object") setStyles(el, v);
    else if (k === "dataset") Object.assign(el.dataset, v);
    else if (k.startsWith("on") && typeof v === "function") el.addEventListener(k.slice(2).toLowerCase(), v);
    else if (k === "for") el.htmlFor = v;
    else if (k in el && k !== "list") el[k] = v;
    else el.setAttribute(k, v === true ? "" : v);
  }
  append(el, children);
  return el;
}

/** Applies a style object; CSS custom properties (--x) need setProperty. */
function setStyles(el, styles) {
  for (const [name, value] of Object.entries(styles)) {
    if (value == null) continue;
    if (name.startsWith("--")) el.style.setProperty(name, value);
    else el.style[name] = value;
  }
}

/** SVG element builder. */
export function s(tag, attrs, ...children) {
  const el = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith("on") && typeof v === "function") el.addEventListener(k.slice(2).toLowerCase(), v);
    else el.setAttribute(k, v);
  }
  append(el, children);
  return el;
}

function append(el, kids) {
  for (const c of kids.flat(Infinity)) {
    if (c == null || c === false) continue;
    el.append(c.nodeType ? c : document.createTextNode(String(c)));
  }
}

export function clear(el) {
  while (el.firstChild) el.removeChild(el.firstChild);
  return el;
}

export function debounce(fn, ms = 150) {
  let t;
  return (...a) => {
    clearTimeout(t);
    t = setTimeout(() => fn(...a), ms);
  };
}

export const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

// ---------- Toasts ----------
export function toast(message, type = "success") {
  const host = document.getElementById("toasts");
  const el = h("div", { class: `toast ${type}`, role: "status" }, h("span", { class: "t-icon" }, icon(type === "error" ? "alert" : "check", 18)), h("span", null, message));
  host.append(el);
  const life = type === "error" ? 6000 : 3200;
  setTimeout(() => {
    el.classList.add("leaving");
    setTimeout(() => el.remove(), 220);
  }, life);
}

export function errorMessage(e) {
  return (e && e.message) || "Something went wrong";
}

/** Runs an async action, surfacing failures as toasts. Returns undefined on failure. */
export async function attempt(fn, successMessage) {
  try {
    const r = await fn();
    if (successMessage) toast(successMessage);
    return r === undefined ? true : r;
  } catch (e) {
    toast(errorMessage(e), "error");
    return undefined;
  }
}

// ---------- Modals ----------
const modalStack = [];

/**
 * Opens a modal. `content({ close })` returns { title, body, footer }.
 * Returns { close, el }. Escape and clicking the backdrop close the top-most modal.
 */
export function openModal({ title, body, footer, size = "", className = "", onClose, closeOnBackdrop = true }) {
  const previouslyFocused = document.activeElement;
  const backdrop = h("div", { class: "modal-backdrop" });
  const modal = h("div", { class: `modal ${size} ${className}`, role: "dialog", "aria-modal": "true", "aria-label": title || "Dialog" });
  if (title) {
    modal.append(
      h("div", { class: "modal-head" }, h("h2", null, title), h("button", { class: "btn-icon btn", type: "button", "aria-label": "Close", onclick: () => api.close() }, icon("x", 18))),
    );
  }
  if (body) modal.append(h("div", { class: "modal-body" }, body));
  if (footer) modal.append(h("div", { class: "modal-foot" }, footer));
  backdrop.append(modal);

  let downOnBackdrop = false;
  backdrop.addEventListener("mousedown", (e) => (downOnBackdrop = e.target === backdrop));
  backdrop.addEventListener("click", (e) => {
    if (closeOnBackdrop && downOnBackdrop && e.target === backdrop) api.close();
  });

  const api = {
    el: modal,
    close() {
      const i = modalStack.indexOf(api);
      if (i === -1) return;
      modalStack.splice(i, 1);
      backdrop.remove();
      if (previouslyFocused && previouslyFocused.focus) previouslyFocused.focus();
      if (onClose) onClose();
    },
  };
  modalStack.push(api);
  document.body.append(backdrop);
  const focusTarget = modal.querySelector("[autofocus], input:not([type=hidden]), textarea, select") || modal.querySelector(".modal-foot .btn-primary");
  if (focusTarget) setTimeout(() => focusTarget.focus(), 30);
  return api;
}

export const hasOpenModal = () => modalStack.length > 0;
export function closeTopModal() {
  const top = modalStack[modalStack.length - 1];
  if (top) top.close();
  return Boolean(top);
}

export function confirmDialog({ title = "Are you sure?", message = "", confirmText = "Confirm", danger = false }) {
  return new Promise((resolve) => {
    let settled = false;
    const done = (v) => {
      if (settled) return;
      settled = true;
      m.close();
      resolve(v);
    };
    const m = openModal({
      title,
      size: "narrow",
      body: h("p", { class: "muted", style: { padding: "2px 0 8px" } }, message),
      footer: [
        h("span", { class: "spacer" }),
        h("button", { class: "btn", type: "button", onclick: () => done(false) }, "Cancel"),
        h("button", { class: `btn ${danger ? "btn-danger" : "btn-primary"}`, type: "button", onclick: () => done(true), autofocus: true }, confirmText),
      ],
      onClose: () => {
        if (!settled) {
          settled = true;
          resolve(false);
        }
      },
    });
  });
}

// ---------- Tooltip (charts) ----------
let tip;
export function showTip(evt, html) {
  if (!tip) {
    tip = h("div", { class: "tooltip" });
    document.body.append(tip);
  }
  clear(tip);
  tip.append(html);
  tip.classList.add("show");
  const pad = 14;
  const r = tip.getBoundingClientRect();
  let x = evt.clientX + pad;
  let y = evt.clientY - r.height - pad;
  if (x + r.width > window.innerWidth - 8) x = evt.clientX - r.width - pad;
  if (y < 8) y = evt.clientY + pad;
  tip.style.left = `${x}px`;
  tip.style.top = `${y}px`;
}
export function hideTip() {
  if (tip) tip.classList.remove("show");
}

// ---------- Shared building blocks ----------
export function field(label, control, error) {
  return h("div", { class: "field" }, label ? h("label", null, label) : null, control, error || null);
}

export function emptyState({ iconName = "inbox", title, text, actionLabel, onAction, compact = false }) {
  return h(
    "div",
    { class: `empty ${compact ? "compact" : ""}` },
    h("div", { class: "art" }, icon(iconName, 28)),
    h("h3", null, title),
    text ? h("p", null, text) : null,
    actionLabel ? h("button", { class: "btn btn-primary", type: "button", onclick: onAction }, icon("plus", 16), actionLabel) : null,
  );
}

export function loadingBlock(rows = 4) {
  return h("div", { class: "loading-block", "aria-busy": "true", "aria-label": "Loading" }, Array.from({ length: rows }, (_, i) => h("div", { class: "skeleton", style: { height: i === 0 ? "88px" : "52px" } })));
}

export function errorBox(e) {
  return h("div", { class: "error-box" }, errorMessage(e));
}

export const PALETTE = ["#8B7CFF", "#42D9C8", "#35C98A", "#F5B94C", "#F06A78", "#5B9DF5", "#E879C9", "#9AA5BD"];

export function colorPicker(initial, onChange) {
  let value = (initial || PALETTE[0]).toUpperCase();
  const input = h("input", { type: "color", value: value.toLowerCase(), "aria-label": "Custom color" });
  const wrap = h("div", { class: "swatches" });
  const paint = () => {
    clear(wrap);
    PALETTE.forEach((c) =>
      wrap.append(h("button", { type: "button", class: value === c ? "on" : "", style: { "--c": c }, "aria-label": c, onclick: () => set(c) })),
    );
    wrap.append(input);
  };
  const set = (c) => {
    value = c.toUpperCase();
    input.value = value.toLowerCase();
    paint();
    onChange && onChange(value);
  };
  input.addEventListener("input", () => set(input.value));
  paint();
  return { el: wrap, get value() { return value; }, set };
}
