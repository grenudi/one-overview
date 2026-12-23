const web = JSON.parse(document.getElementById("web").textContent);
const stage = document.getElementById("stage"), about = document.getElementById("about"), choice = document.getElementById("level");
const off = new Set();
const shown = () => [...document.querySelectorAll(".level.shown svg")].find(svg => svg.getClientRects().length);
const make = (tag, text) => Object.assign(document.createElement(tag), text === undefined ? {} : { textContent: text });

// the view of each picture, moved and scaled through its viewBox
const box = svg => svg.getAttribute("viewBox").split(/\s+/).map(Number);
const look = (svg, b) => svg.setAttribute("viewBox", b.join(" "));
function place(svg, x, y) {
  const p = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM().inverse());
  return [p.x, p.y];
}
function zoom(svg, factor, x, y) {
  const [px, py] = place(svg, x, y), [l, t, w, h] = box(svg);
  look(svg, [px - (px - l) * factor, py - (py - t) * factor, w * factor, h * factor]);
}
stage.addEventListener("wheel", e => { e.preventDefault(); zoom(shown(), e.deltaY > 0 ? 1.15 : 1 / 1.15, e.clientX, e.clientY); }, { passive: false });
const fingers = new Map();
let moved = 0;
stage.addEventListener("pointerdown", e => { fingers.set(e.pointerId, [e.clientX, e.clientY]); moved = 0; });
addEventListener("pointerup", e => fingers.delete(e.pointerId));
addEventListener("pointercancel", e => fingers.delete(e.pointerId));
stage.addEventListener("pointermove", e => {
  if (!fingers.has(e.pointerId)) return;
  const svg = shown(), before = [...fingers.values()], was = fingers.get(e.pointerId);
  const from = place(svg, ...was), to = place(svg, e.clientX, e.clientY);
  moved += Math.hypot(e.clientX - was[0], e.clientY - was[1]);
  fingers.set(e.pointerId, [e.clientX, e.clientY]);
  if (before.length === 2) {
    const after = [...fingers.values()], apart = f => Math.hypot(f[0][0] - f[1][0], f[0][1] - f[1][1]);
    zoom(svg, apart(before) / Math.max(1, apart(after)), (after[0][0] + after[1][0]) / 2, (after[0][1] + after[1][1]) / 2);
  } else {
    const [l, t, w, h] = box(svg);
    look(svg, [l + from[0] - to[0], t + from[1] - to[1], w, h]);
  }
});

// all that is drawn, and a little room; the key is not shown here, so its place is not kept
function fit() {
  const svg = shown(), b = svg.getBBox(), room = 24;
  look(svg, [b.x - room, b.y - room, b.width + 2 * room, b.height + 2 * room]);
}
function show(level) {
  for (const l of document.querySelectorAll(".level")) l.classList.toggle("shown", l.id === "level-" + level);
  choice.value = level;
  fit();
}
choice.addEventListener("change", () => { show(choice.value); forget(); });
document.getElementById("whole").addEventListener("click", () => { forget(); fit(); });
addEventListener("resize", fit);

for (const { id: kind, says, means } of web.kinds) {
  const label = Object.assign(make("label"), { title: means }), tick = Object.assign(make("input"), { type: "checkbox", checked: true });
  tick.addEventListener("change", () => {
    tick.checked ? off.delete(kind) : off.add(kind);
    for (const link of document.querySelectorAll(".link:not(.key)")) link.classList.toggle("off", link.dataset.kind.split(" ").every(k => off.has(k)));
  });
  label.append(tick, " " + says);
  document.getElementById("kinds").append(label);
}

function forget() {
  about.hidden = true;
  for (const part of document.querySelectorAll(".dim")) part.classList.remove("dim");
}
function tell(id) {
  const ofGroups = choice.value === "groups", cluster = ofGroups && web.clusters.find(c => c.id === id);
  const thing = !ofGroups && web.things.find(t => t.id === id);
  const links = web.relations.filter(r => r.from === id || r.to === id);
  const near = new Set([id]);
  for (const link of document.querySelectorAll(".link:not(.key)")) {
    const mine = link.dataset.from === id || link.dataset.to === id;
    link.classList.toggle("dim", !mine);
    if (mine) near.add(link.dataset.from).add(link.dataset.to);
  }
  for (const node of document.querySelectorAll(".thing")) node.classList.toggle("dim", !near.has(node.dataset.thing));
  about.replaceChildren();
  about.hidden = false;
  if (thing) {
    about.append(make("h2", thing.id), make("p", thing.line), make("p", thing.sort + (thing.note ? ", " + thing.note : "")));
    about.append(Object.assign(make("a", "Its home"), { href: thing.home }));
    if (thing.site) about.append(" ", Object.assign(make("a", "Its site"), { href: thing.site }));
    about.append(list(ofGroups, links.flatMap(r => r.kinds.map(k => [r.from, web.kinds.find(one => one.id === k).says, r.to])), id));
  } else if (cluster) {
    const open = make("button", "Show this group");
    open.addEventListener("click", () => { show("group-" + id); forget(); });
    about.append(make("h2", cluster.title), make("p", cluster.line), open, list(ofGroups, cluster.members.map(m => [m, "", ""])));
  }
}
function list(ofGroups, rows, self) {
  const ul = make("ul");
  for (const [from, says, to] of rows) {
    const li = make("li");
    for (const [name, isThing] of [[from, true], [says, false], [to, true]]) {
      if (!name) continue;
      if (!isThing || name === self) { li.append(isThing ? name : ` ${name} `); continue; }
      const b = make("button", name);
      b.addEventListener("click", () => { if (ofGroups || !shown().querySelector(`[data-thing="${CSS.escape(name)}"]`)) show("everything"); tell(name); });
      li.append(b);
    }
    ul.append(li);
  }
  return ul;
}
stage.addEventListener("click", e => {
  if (moved > 5) return;
  const node = e.target.closest(".thing");
  node ? tell(node.dataset.thing) : forget();
});
show(choice.options[0].value);
