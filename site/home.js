"use strict";
const stage = document.getElementById("stage");
for (const b of document.querySelectorAll("[data-app]")) b.onclick = () => {
  for (const o of document.querySelectorAll("[data-app]")) o.setAttribute("aria-pressed", String(o === b));
  const to = new URL(`${root}app/?example=${b.dataset.app}`, location.href).href;
  if (stage.src) stage.contentWindow.location.replace(to);
  else stage.dataset.src = to;
};
