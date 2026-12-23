const data = JSON.parse(document.getElementById("data").textContent);
const stage = document.getElementById("stage"), about = document.getElementById("about"), note = document.getElementById("note");
const selects = Object.fromEntries(["level", "layout", "router", "labels"].map(id => [id, document.getElementById(id)]));
const make = (tag, text) => Object.assign(document.createElement(tag), text === undefined ? {} : { textContent: text });

// what is shown, and what the reader has chosen himself; what he has not, the page picks
const chosen = { layout: null, router: null, labels: null };
let level = data.levels[0], view;
const web = () => data.webs[level.web];
const svg = () => document.querySelector(`#level-${CSS.escape(level.id)} svg`);

// --- which view: of those that may be shown, one that can be read in this window and crosses the fewest links ---
const smallestReadable = 0.6; // of the size the picture is drawn at: its 13 px names are then 8 px
const scale = v => Math.min(stage.clientWidth / v.places.box[2], stage.clientHeight / v.places.box[3]);
function best(views) {
  const readable = views.filter(v => scale(v) >= smallestReadable);
  return readable.length
    ? readable.reduce((a, b) => b.crossings < a.crossings || (b.crossings === a.crossings && scale(b) > scale(a)) ? b : a)
    : views.reduce((a, b) => scale(b) > scale(a) ? b : a);
}
function pick() {
  let views = level.views;
  for (const key of ["layout", "router"]) {
    const narrowed = views.filter(v => v[key] === chosen[key]);
    if (narrowed.length) views = narrowed;
  }
  return best(views);
}

// --- moving the parts of the picture to where the view has them ---
const moveTo = (part, spot) => spot && part.setAttribute("transform", `translate(${spot[0]} ${spot[1]})`);
function arrange(picture, places) {
  picture.setAttribute("viewBox", places.box.join(" "));
  for (const node of picture.querySelectorAll(".thing")) moveTo(node, places.things[node.dataset.thing]);
  for (const circle of picture.querySelectorAll(".cluster")) {
    const there = places.circles[circle.dataset.cluster];
    circle.style.display = there ? "" : "none";
    if (there) circle.querySelector("path").setAttribute("d", there.d);
  }
  for (const name of picture.querySelectorAll("[data-name]")) {
    const there = places.circles[name.dataset.name];
    name.style.display = there ? "" : "none";
    if (there) moveTo(name, there.name);
  }
  for (const link of picture.querySelectorAll(".link")) {
    const there = places.links[link.dataset.link], words = link.querySelector(".words");
    link.querySelector("path").setAttribute("d", there.d);
    if (words) moveTo(words, there.words);
  }
  picture.classList.toggle("nocircles", !Object.keys(places.circles).length);
}

function offer() {
  const layouts = new Set(level.views.map(v => v.layout));
  const routers = new Set(level.views.filter(v => v.layout === view.layout).map(v => v.router));
  for (const o of selects.layout.options) o.disabled = !layouts.has(o.value);
  for (const o of selects.router.options) o.disabled = !routers.has(o.value);
  selects.layout.value = view.layout;
  selects.router.value = view.router;
  selects.labels.value = labels();
}
const labels = () => chosen.labels || (level.labelled ? "always" : "pointed");

function draw() {
  view = pick();
  arrange(svg(), view.places);
  svg().classList.toggle("quiet", labels() === "pointed");
  offer();
}

function show(id) {
  level = data.levels.find(l => l.id === id);
  selects.level.value = id;
  for (const l of document.querySelectorAll(".level")) l.classList.toggle("shown", l.id === "level-" + id);
  note.textContent = level.note;
  note.hidden = !level.note;
  forget();
  listKinds();
  draw();
}

selects.level.addEventListener("change", () => show(selects.level.value));
for (const key of ["layout", "router", "labels"]) {
  selects[key].addEventListener("change", () => {
    if (key === "router") chosen.layout = view.layout; // the arrows offered are those of the layout on screen
    chosen[key] = selects[key].value;
    draw();
  });
}
document.getElementById("whole").addEventListener("click", () => { forget(); draw(); });
addEventListener("resize", draw);

// --- zoom and drag, through the picture's viewBox ---
const box = picture => picture.getAttribute("viewBox").split(/\s+/).map(Number);
const look = (picture, b) => picture.setAttribute("viewBox", b.join(" "));
function place(picture, x, y) {
  const p = new DOMPoint(x, y).matrixTransform(picture.getScreenCTM().inverse());
  return [p.x, p.y];
}
function zoom(picture, factor, x, y) {
  const [px, py] = place(picture, x, y), [l, t, w, h] = box(picture);
  look(picture, [px - (px - l) * factor, py - (py - t) * factor, w * factor, h * factor]);
}
stage.addEventListener("wheel", e => { e.preventDefault(); zoom(svg(), e.deltaY > 0 ? 1.15 : 1 / 1.15, e.clientX, e.clientY); }, { passive: false });
const fingers = new Map();
let moved = 0;
stage.addEventListener("pointerdown", e => { fingers.set(e.pointerId, [e.clientX, e.clientY]); moved = 0; });
addEventListener("pointerup", e => fingers.delete(e.pointerId));
addEventListener("pointercancel", e => fingers.delete(e.pointerId));
stage.addEventListener("pointermove", e => {
  if (!fingers.has(e.pointerId)) return;
  const picture = svg(), before = [...fingers.values()], was = fingers.get(e.pointerId);
  const from = place(picture, ...was), to = place(picture, e.clientX, e.clientY);
  moved += Math.hypot(e.clientX - was[0], e.clientY - was[1]);
  fingers.set(e.pointerId, [e.clientX, e.clientY]);
  if (before.length === 2) {
    const after = [...fingers.values()], apart = f => Math.hypot(f[0][0] - f[1][0], f[0][1] - f[1][1]);
    zoom(picture, apart(before) / Math.max(1, apart(after)), (after[0][0] + after[1][0]) / 2, (after[0][1] + after[1][1]) / 2);
  } else {
    const [l, t, w, h] = box(picture);
    look(picture, [l + from[0] - to[0], t + from[1] - to[1], w, h]);
  }
});

// --- the kinds of link, to switch off and on ---
const off = new Set();
const hideOff = () => {
  for (const link of svg().querySelectorAll(".link")) link.classList.toggle("off", link.dataset.kind.split(" ").every(k => off.has(k)));
};
function listKinds() {
  const list = document.getElementById("kinds");
  list.replaceChildren();
  for (const { id: kind, says, means } of web().kinds) {
    const label = Object.assign(make("label"), { title: means }), tick = Object.assign(make("input"), { type: "checkbox", checked: !off.has(kind) });
    tick.addEventListener("change", () => { tick.checked ? off.delete(kind) : off.add(kind); hideOff(); });
    label.append(tick, " " + says);
    list.append(label);
  }
  hideOff();
}

// --- what a thing is, and its links ---
const linksOf = (picture, id) => [...picture.querySelectorAll(".link")].filter(l => l.dataset.from === id || l.dataset.to === id);
let told = null;
function nearTo(id) {
  for (const link of svg().querySelectorAll(".link")) link.classList.remove("near");
  if (id) for (const link of linksOf(svg(), id)) link.classList.add("near");
}
function forget() {
  told = null;
  about.hidden = true;
  for (const part of document.querySelectorAll(".dim, .near")) part.classList.remove("dim", "near");
}
function tell(id) {
  const ofGroups = level.id === "groups", cluster = ofGroups && web().clusters.find(c => c.id === id);
  const thing = !ofGroups && web().things.find(t => t.id === id);
  const links = web().relations.filter(r => r.from === id || r.to === id);
  const nameOf = i => (web().things.find(t => t.id === i) || { name: i }).name;
  const near = new Set([id]);
  told = id;
  for (const link of svg().querySelectorAll(".link")) {
    const mine = link.dataset.from === id || link.dataset.to === id;
    link.classList.toggle("dim", !mine);
    if (mine) near.add(link.dataset.from).add(link.dataset.to);
  }
  for (const node of svg().querySelectorAll(".thing")) node.classList.toggle("dim", !near.has(node.dataset.thing));
  nearTo(id);
  about.replaceChildren();
  about.hidden = false;
  if (thing) {
    about.append(make("h2", thing.name), make("p", thing.line), make("p", thing.sort + (thing.note ? ", " + thing.note : "")));
    if (thing.home) about.append(Object.assign(make("a", "Its home"), { href: thing.home }));
    if (thing.site) about.append(" ", Object.assign(make("a", "Its site"), { href: thing.site }));
    about.append(list(links.flatMap(r => r.kinds.map(k => [r.from, web().kinds.find(one => one.id === k).says, r.to])), id, nameOf));
  } else if (cluster) {
    const open = make("button", "Show this group");
    open.addEventListener("click", () => show("group-" + id));
    about.append(make("h2", cluster.title), make("p", cluster.line), open, list(cluster.members.map(m => [m, "", ""]), null, nameOf));
  }
}
function list(rows, self, nameOf) {
  const ul = make("ul");
  for (const [from, says, to] of rows) {
    const li = make("li");
    for (const [id, isThing] of [[from, true], [says, false], [to, true]]) {
      if (!id) continue;
      if (!isThing || id === self) { li.append(isThing ? nameOf(id) : ` ${id} `); continue; }
      const b = make("button", nameOf(id));
      b.addEventListener("click", () => {
        if (!svg().querySelector(`[data-thing="${CSS.escape(id)}"]`)) show("everything");
        tell(id);
      });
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
// a mouse points without clicking
stage.addEventListener("pointerover", e => {
  const node = e.pointerType === "mouse" && e.target.closest(".thing");
  if (node) nearTo(node.dataset.thing);
});
stage.addEventListener("pointerout", e => {
  if (e.pointerType === "mouse" && e.target.closest(".thing")) nearTo(told);
});

show(level.id);
