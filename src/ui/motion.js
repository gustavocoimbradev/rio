"use strict";
// How things move: quickly, in one direction, and never for someone who asked the system for less motion.
const motion = (() => {
  const less = matchMedia("(prefers-reduced-motion: reduce)");
  const OUT = "cubic-bezier(.16, 1, .3, 1)", IN = "cubic-bezier(.4, 0, 1, 1)";
  const run = (e, frames, options) => less.matches ? Promise.resolve()
    : e.animate(frames, { easing: OUT, fill: "backwards", ...options }).finished.catch(() => {});

  /** Brings things in one after the other. */
  function enter(all, { y = 12, x = 0, step = 45, duration = 480 } = {}) {
    [...all].slice(0, 14).forEach((e, i) =>
      run(e, [{ opacity: 0, transform: `translate(${x}px, ${y}px)` }, { opacity: 1, transform: "none" }], { duration, delay: i * step }));
  }
  /** Takes something away. What comes next is decided by who called. */
  const leave = (e, y = -8) => run(e, [{ opacity: 1, transform: "none" }, { opacity: 0, transform: `translateY(${y}px)` }],
    { duration: 170, easing: IN, fill: "both" });
  /** Slides a pane in or out while what is beside it makes room. */
  function pane(e, on) {
    for (const a of e.getAnimations()) a.cancel();
    if (on) e.hidden = false;
    const under = getComputedStyle(e.parentElement).flexDirection === "column";
    const side = under ? "marginBottom" : "marginRight";
    const away = { [side]: `-${under ? e.offsetHeight : e.offsetWidth}px`, opacity: 0 }, here = { [side]: "0px", opacity: 1 };
    if (on) return run(e, [away, here], { duration: 380 });
    if (less.matches) return void (e.hidden = true);
    const a = e.animate([here, away], { duration: 200, easing: IN });
    a.onfinish = () => { e.hidden = true; };
  }
  return { enter, leave, pane };
})();
