const data = JSON.parse(document.getElementById("data").textContent);
const stage = document.getElementById("stage"), about = document.getElementById("about"), note = document.getElementById("note");
const selects = Object.fromEntries(["level", "layout", "router", "labels"].map(id => [id, document.getElementById(id)]));
const make = (tag, text) => Object.assign(document.createElement(tag), text === undefined ? {} : { textContent: text });

// what is shown, and what the reader has chosen; what he has not, the page picks. layout is the title a reader picks.
const chosen = { layout: null, router: null, labels: null };
// where each place stands: whether it is shown, and what was read, fetched once as it changes by the hour
const now = { on: false, data: null, problem: null };
// the view an address names: it holds for the level it was opened on, until the reader chooses another
let named = null;
const off = new Set(); // the kinds of link switched off
let level = data.levels[0], view, told = null;
const web = () => data.webs[level.web];
const svg = () => document.querySelector(`#level-${CSS.escape(level.id)} svg`);

// --- which view: of those that may be shown and need not be asked for, one that can be read in this window and crosses the fewest links ---
const smallestReadable = 0.6; // of the size the picture is drawn at: its 13 px names are then 8 px
const scale = v => Math.min(stage.clientWidth / v.places.box[2], stage.clientHeight / v.places.box[3]);
function best(views) {
  const readable = views.filter(v => scale(v) >= smallestReadable);
  return readable.length
    ? readable.reduce((a, b) => b.crossings < a.crossings || (b.crossings === a.crossings && scale(b) > scale(a)) ? b : a)
    : views.reduce((a, b) => scale(b) > scale(a) ? b : a);
}
function pick() {
  const wanted = named || chosen;
  let views = level.views.filter(v => !v.asked || v.title === wanted.layout);
  if (!views.length) views = level.views;
  for (const [choice, of] of [["variant", "layout"], ["layout", "title"], ["router", "router"]]) {
    const narrowed = views.filter(v => v[of] === wanted[choice]);
    if (narrowed.length) views = narrowed;
  }
  return best(views);
}

// --- the address: it always names what is shown, so that a link shows the same picture ---
function writeAddress() {
  const address = new URLSearchParams({ show: level.id, layout: view.layout, arrows: view.router });
  if (chosen.labels) address.set("labels", chosen.labels); // else the level's own, which every window gets
  if (off.size) address.set("hide", [...off].join(","));
  if (now.on) address.set("now", "1");
  if (told) address.set("thing", told);
  if (location.hash !== "#" + address) history.replaceState(null, "", "#" + address); // browsers limit how often
}
function readAddress() {
  const address = new URLSearchParams(location.hash.slice(1));
  const there = data.levels.find(l => l.id === address.get("show")) || data.levels[0];
  const found = there.views.find(v => v.layout === address.get("layout"));
  const asNamed = found && { variant: found.layout, layout: found.title, router: address.get("arrows") };
  chosen.labels = ["always", "pointed"].includes(address.get("labels")) ? address.get("labels") : null;
  off.clear();
  for (const kind of (address.get("hide") || "").split(",")) if (kind) off.add(kind);
  now.on = address.get("now") === "1";
  show(there.id, asNamed);
  const thing = address.get("thing");
  if (thing && svg().querySelector(`[data-thing="${CSS.escape(thing)}"]`)) tell(thing);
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
}

// --- gliding there: things, names and words move, links and circles bend from the old shape into the new ---
const takes = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 600; // ms
const points = 48; // along a link or a circle's edge while it bends
let gliding = 0;
const between = (from, to, share) => from.map((v, i) => v + (to[i] - v) * share);
const spotOf = part => { const m = part.transform.baseVal.consolidate().matrix; return [m.e, m.f]; };
function walked(path) {
  const long = path.getTotalLength();
  return Array.from({ length: points + 1 }, (_, i) => { const p = path.getPointAtLength(long * i / points); return [p.x, p.y]; });
}
function move(part, to) {
  if (!to) return () => {};
  const from = spotOf(part);
  return share => moveTo(part, between(from, to, share));
}
function bend(path, to) {
  const from = walked(path);
  path.setAttribute("d", to);
  const there = walked(path), closed = to.endsWith("Z") ? "Z" : "";
  return share => path.setAttribute("d", "M" + from.map((p, i) => between(p, there[i], share).join(" ")).join("L") + closed);
}
function glide(picture, places) {
  if (!takes) return arrange(picture, places);
  const moves = [];
  const from = box(picture);
  moves.push(share => look(picture, between(from, places.box, share)));
  for (const node of picture.querySelectorAll(".thing")) moves.push(move(node, places.things[node.dataset.thing]));
  for (const circle of picture.querySelectorAll(".cluster")) {
    const there = places.circles[circle.dataset.cluster];
    if (there && circle.style.display !== "none") moves.push(bend(circle.querySelector("path"), there.d));
    else circle.style.display = "none"; // one that comes or goes does not bend: it is there at the end, or not
  }
  for (const name of picture.querySelectorAll("[data-name]")) {
    const there = places.circles[name.dataset.name];
    if (there && name.style.display !== "none") moves.push(move(name, there.name));
    else name.style.display = "none";
  }
  for (const link of picture.querySelectorAll(".link")) {
    const there = places.links[link.dataset.link], words = link.querySelector(".words");
    if (!link.classList.contains("off")) moves.push(bend(link.querySelector("path"), there.d)); // one not shown has no length to walk
    if (words) moves.push(move(words, there.words));
  }
  let began;
  const step = now => {
    began ??= now;
    const share = Math.min(1, (now - began) / takes), eased = share * share * (3 - 2 * share);
    if (share === 1) return arrange(picture, places);
    for (const one of moves) one(eased);
    gliding = requestAnimationFrame(step);
  };
  step(performance.now());
}

function offer() {
  const layouts = new Set(level.views.map(v => v.title));
  const routers = new Set(level.views.filter(v => v.title === view.title).map(v => v.router));
  for (const o of selects.layout.options) o.disabled = !layouts.has(o.value);
  for (const o of selects.router.options) o.disabled = !routers.has(o.value);
  selects.layout.value = view.title;
  selects.router.value = view.router;
  selects.labels.value = labels();
}
const labels = () => chosen.labels || (level.labelled ? "always" : "pointed");

// smoothly: gliding from where the parts are now; else at once, as for another picture
function draw(smoothly) {
  const picture = svg();
  cancelAnimationFrame(gliding);
  view = pick();
  picture.classList.toggle("nocircles", !Object.keys(view.places.circles).length);
  picture.classList.toggle("quiet", labels() === "pointed");
  for (const link of picture.querySelectorAll(".link")) link.classList.toggle("unfit", view.unfit.includes(+link.dataset.link));
  const [crossed, sure] = [view.unfit.length, view.atLeast];
  const cannot = crossed === sure ? "cannot be drawn without crossing others" : `cross others here; at least ${sure} must, and this picture is too thick to find the fewest`;
  const crossing = crossed && `${crossed} of ${view.places.links.length} links, in yellow, ${cannot}. A weak sign: things that rightly share the same foundations do this too.`;
  said = [level.note, crossing].filter(Boolean).join(" ");
  smoothly ? glide(picture, view.places) : arrange(picture, view.places);
  offer();
  paint();
  writeAddress();
}

// --- now: each place marked by how it moves and what it waits for, with how old that is ---
let said = ""; // what the level and its view say above the picture
const groupsShown = () => level.id === "groups";
const flowShown = () => level.id.startsWith("flow-");
const stateOf = id => now.data && (groupsShown() ? now.data.groups : now.data.places)[id];
const hoursOld = () => (Date.now() - Date.parse(now.data.readAt)) / 36e5;
const old = () => hoursOld() > 24;
const readAgo = () => `${old() ? "Old: read" : "Read"} ${age()}`;
function age() {
  const hours = hoursOld();
  if (hours < 1) return "less than an hour ago";
  return hours < 48 ? `${Math.floor(hours)} h ago` : `${Math.floor(hours / 24)} days ago`;
}
const onWhat = waits => waits.map(w => `${w.kind} ${w.count}`).join(", ");

function legend() {
  if (now.problem) return ["Now is not known: what was read could not be fetched."];
  if (!now.data) return ["Reading where each place stands..."];
  const keys = [["today", "moved in the last day"], ["week", "moved in the last week"], ["quiet", "quiet for a week"],
    ["unknown", "not known"], ["waits", "waits on the author"]].map(([key, says]) => {
    const one = make("span");
    one.append(Object.assign(make("i"), { className: "key " + key }), says);
    return one;
  });
  const read = make(old() ? "strong" : "span", `${readAgo()}.`);
  return flowShown() ? [read, " A flow's steps are not places."] : [read, ...keys];
}

function paint() {
  const picture = svg();
  document.body.classList.toggle("now", now.on);
  document.body.classList.toggle("stale", now.on && !!now.data && old());
  document.getElementById("now").setAttribute("aria-pressed", now.on);
  for (const badge of picture.querySelectorAll(".badge")) badge.remove();
  for (const node of picture.querySelectorAll(".thing")) {
    node.classList.remove("move-today", "move-week", "move-quiet", "move-unknown", "waits");
    if (!now.on || !now.data || flowShown()) continue;
    const state = stateOf(node.dataset.thing);
    node.classList.add("move-" + (state ? state.move : "unknown"));
    if (!state || !state.waits.length) continue;
    node.classList.add("waits");
    const shape = node.querySelector("path, rect").getBBox();
    const badge = document.createElementNS("http://www.w3.org/2000/svg", "text");
    badge.setAttribute("class", "badge");
    badge.setAttribute("y", shape.y - 9);
    badge.textContent = "waits: " + onWhat(state.waits);
    node.append(badge);
  }
  note.replaceChildren(said, ...(now.on ? [said ? " " : "", ...legend()] : []));
  note.hidden = !said && !now.on;
  if (!told) rest();
}

// with nothing clicked: in now, who waits, and of what moves the most: the picture shows the rest
const shownMoving = 8;
function rest() {
  about.replaceChildren();
  about.hidden = !now.on || !now.data;
  if (about.hidden) return;
  const places = now.data.places;
  const rows = (ids, after, none = "None.") => {
    const ul = make("ul");
    for (const id of ids) {
      const li = make("li"), place = places[id], b = make("button", place.name);
      b.addEventListener("click", () => go(id));
      li.append(b, ": " + after(place));
      ul.append(li);
    }
    return ids.length ? ul : make("p", none);
  };
  const of = move => Object.values(places).filter(p => p.move === move).length;
  about.append(make("h2", "Now"), make("p", `${readAgo()}.`),
    make("h3", "Waiting on the author"), rows(now.data.waiting, p => onWhat(p.waits), "No place is known to."),
    ...(now.data.unnamed.length ? [make("p", "Something waits there and its base does not say on whom:"), rows(now.data.unnamed, p => p.unnamed)] : []),
    ...(now.data.unasked.length ? [make("p", `Of ${now.data.unasked.length} places it is not known whether they wait on the author.`)] : []),
    make("h3", "Moved in the last day"), rows(now.data.moving.slice(0, shownMoving), p => `${p.day} landed`),
    ...(now.data.moving.length > shownMoving ? [make("p", `And ${now.data.moving.length - shownMoving} more, green in the picture.`)] : []),
    make("p", `Moved earlier in the week: ${of("week")}. Quiet: ${of("quiet")}. Not known: ${of("unknown")}.`),
    make("p", "How close each place is to its purpose is not known."));
}

// to a place from a list: in the picture shown, else in the one that holds everything
function go(id) {
  if (!svg().querySelector(`[data-thing="${CSS.escape(id)}"]`)) show("everything");
  tell(id);
}

function nowOf(id) {
  const place = now.data && now.data.places[id];
  if (!place) return [];
  const read = make("p", `${readAgo()} from ${place.from}.`);
  read.className = "from";
  return [make("h3", "Now"), ...place.says.map(s => make("p", s)), read];
}

function show(id, as = null) {
  named = as;
  level = data.levels.find(l => l.id === id);
  selects.level.value = id;
  for (const l of document.querySelectorAll(".level")) l.classList.toggle("shown", l.id === "level-" + id);
  unmark();
  listKinds();
  draw(false);
}

selects.level.addEventListener("change", () => show(selects.level.value));
for (const key of ["layout", "router", "labels"]) {
  selects[key].addEventListener("change", () => {
    if (key === "router") chosen.layout = view.title; // the arrows offered are those of the layout on screen
    if (key !== "labels") named = null;
    chosen[key] = selects[key].value;
    draw(true);
  });
}
document.getElementById("whole").addEventListener("click", () => { forget(); draw(false); });
addEventListener("resize", () => draw(false));
addEventListener("hashchange", readAddress);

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
const hideOff = () => {
  for (const link of svg().querySelectorAll(".link")) link.classList.toggle("off", link.dataset.kind.split(" ").every(k => off.has(k)));
};
function listKinds() {
  const list = document.getElementById("kinds");
  list.replaceChildren();
  for (const { id: kind, says, means } of web().kinds) {
    const label = Object.assign(make("label"), { title: means }), tick = Object.assign(make("input"), { type: "checkbox", checked: !off.has(kind) });
    tick.addEventListener("change", () => { tick.checked ? off.delete(kind) : off.add(kind); hideOff(); writeAddress(); });
    label.append(tick, " " + says);
    list.append(label);
  }
  hideOff();
}

// --- what a thing is, and its links ---
const linksOf = (picture, id) => [...picture.querySelectorAll(".link")].filter(l => l.dataset.from === id || l.dataset.to === id);
function nearTo(id) {
  for (const link of svg().querySelectorAll(".link")) link.classList.remove("near");
  if (id) for (const link of linksOf(svg(), id)) link.classList.add("near");
}
function unmark() {
  told = null;
  about.hidden = true;
  for (const part of document.querySelectorAll(".dim, .near")) part.classList.remove("dim", "near");
}
function forget() {
  unmark();
  rest();
  writeAddress();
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
    about.append(...nowOf(id));
    if (web() === data.webs[data.levels.find(l => l.id === "everything").web])
      for (const f of data.findings.filter(f => f.from === id || f.to === id))
        about.append(Object.assign(make("p", `${f.says} (${f.principle}) What would settle it: ${f.settles} ${f.stands}`), { className: "finding" }));
    about.append(list(links.flatMap(r => r.kinds.map(k => [r.from, web().kinds.find(one => one.id === k).says, r.to])), id, nameOf));
  } else if (cluster) {
    const open = make("button", "Show this group");
    open.addEventListener("click", () => show("group-" + id));
    const state = now.on && stateOf(id);
    const waits = state && state.waits.length ? [make("p", `Waits on the author: ${onWhat(state.waits)}.`)] : [];
    about.append(make("h2", cluster.title), make("p", cluster.line), ...waits, open, list(cluster.members.map(m => [m, "", ""]), null, nameOf));
  }
  writeAddress();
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

document.getElementById("now").addEventListener("click", () => {
  now.on = !now.on;
  paint();
  if (told) tell(told);
  writeAddress();
});

readAddress();
fetch(data.now, { cache: "no-cache" })
  .then(answer => answer.ok ? answer.json() : Promise.reject(new Error(answer.status)))
  .then(read => { now.data = read; })
  .catch(problem => { now.problem = problem; })
  .finally(() => { paint(); if (told) tell(told); });
