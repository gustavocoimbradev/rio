"use strict";
const play = document.getElementById("play"), pick = document.getElementById("pick");
const rio = () => play.contentWindow.web;
function show(query, hash = "") {
  const to = new URL(`${root}app/?visual${query.replace("?", "&")}${hash}`, location.href).href;
  if (play.src) play.contentWindow.location.replace(to);
  else play.src = to;
}
pick.value = new URLSearchParams(location.search).get("example") ?? "";
show(location.search, location.hash);
pick.onchange = () => {
  if (rio() && rio().code() !== rio().original() && !confirm(words["Leave what you changed and start from another app?"])) return void (pick.value = "");
  const query = pick.value ? `?example=${pick.value}` : "";
  history.replaceState(null, "", location.pathname + query);
  show(query);
};
addEventListener("hashchange", () => show("", location.hash));
document.getElementById("share").onclick = async e => copy(`${location.origin}${location.pathname}#code=${await pack(rio().code())}`, e.target);
document.getElementById("save").onclick = () => {
  const code = rio().code();
  const name = (code.match(/^app "([^"]+)"/m)?.[1] ?? "app").normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "app";
  const a = el("a", { href: URL.createObjectURL(new Blob([code], { type: "text/plain" })), download: `${name}.rio` });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 5000);
};
