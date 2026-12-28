// The language of the window: the one of the computer, or the one chosen in the View menu.
const tongue = (() => {
  const TONGUES = { en: "English", pt: "Português", es: "Español" };
  const mine = navigator.language.toLowerCase().split("-")[0];
  const chosen = () => localStorage.getItem("language") ?? "system";
  // A page that shows rio can say which language it wants.
  const page = document.documentElement.dataset.tongue;
  const asked = page ?? window.frameElement?.dataset.language ?? chosen();
  const id = asked in TONGUES ? asked : mine in TONGUES ? mine : "en";
  // Dates and numbers follow the person's country when it speaks the same language.
  const locale = id === mine ? navigator.language : { en: asked === "en" ? "en-US" : navigator.language, pt: "pt-BR", es: "es" }[id];
  document.documentElement.lang = page ?? id;
  return { TONGUES, id, locale, chosen, set: to => localStorage.setItem("language", to) };
})();
const meaning = text => tongue.id === "en" ? text : MEANINGS[text]?.[tongue.id === "pt" ? 0 : 1];
/** A text of the window in its language, with what goes in each {}. */
function t(text, ...values) {
  const found = meaning(text);
  if (found == null) console.warn(`No translation: ${text}`);
  return (found ?? text).replace(/\{\}/g, () => values.shift());
}
// Messages come from rio in English and already filled in, so the text they were made from is found by its shape.
const shapes = Object.keys(MEANINGS).filter(k => k.includes("{}") && k.replaceAll("{}", "").trim().length > 3)
  .sort((a, b) => b.replaceAll("{}", "").length - a.replaceAll("{}", "").length)
  .map(k => [k, new RegExp(`^${k.split("{}").map(p => p.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("([^]*?)")}$`)]);
/** A message of rio, in the language of the window. What isn't known stays as it is. */
function told(message, depth = 0) {
  if (tongue.id === "en" || typeof message !== "string" || depth > 3) return message;
  if (Object.hasOwn(MEANINGS, message)) return meaning(message);
  for (const [text, shape] of shapes) {
    const found = message.match(shape);
    if (found) return t(text, ...found.slice(1).map(v => told(v, depth + 1)));
  }
  return message;
}
