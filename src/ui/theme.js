"use strict";
// Runs before the page is drawn, so the wrong colors never flash.
const theme = {
  // An app with its own colors may only work in light or in dark.
  forced: null,
  get: () => localStorage.getItem("theme") ?? "system",
  set(id) {
    localStorage.setItem("theme", id);
    theme.apply();
  },
  apply() {
    const id = theme.forced ?? theme.get();
    const dark = id === "dark" || (id === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  },
};
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", theme.apply);
addEventListener("storage", theme.apply);
theme.apply();
