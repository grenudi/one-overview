// =========================================================================
// HELIOS · Holistic Gesture Codex — High-Level Application Orchestrator
// =========================================================================

import "@fontsource/ibm-plex-mono/400.css";
import "@fontsource/ibm-plex-mono/500.css";
import "@fontsource/ibm-plex-mono/600.css";
import "@fontsource-variable/space-grotesk";
import "@fontsource-variable/material-symbols-rounded/fill.css";
import "./style.css";

import { HeliosAudioEngine } from "./holistic/audio.ts";
import { mountScene, syncBasisHighlights } from "./holistic/cards.ts";
import { initControls } from "./holistic/controls.ts";
import { LAYOUT_NAMES, createGraphData } from "./holistic/data.ts";
import { createGestureController } from "./holistic/gesture.ts";
import { createInteractionController } from "./holistic/interaction.ts";
import { computeLayoutTargets, getContentWorldBounds, isSpectra, smoothstep } from "./holistic/layouts.ts";
import { stepPhysics } from "./holistic/physics.ts";
import { drawBackgroundAndGuides, readThemePalette, renderEdges } from "./holistic/renderer.ts";
import { drawReticle } from "./holistic/reticle.ts";
import { createRevealEngine } from "./holistic/reveal.ts";
import type { AppState, ConceptNode, ControlsController, DomRefs, InteractionController } from "./holistic/types.ts";

const dom = collectDom();
const bgCtx = dom.bgCanvas.getContext("2d", { alpha: true })!;
const retCtx = dom.retCanvas.getContext("2d", { alpha: true })!;

const graph = createGraphData();
const state = createInitialState(graph.edges.length);

let controls: ControlsController | null = null;
const audio = new HeliosAudioEngine({ onStateChange: () => controls?.syncAudioUI() });
const reveal = createRevealEngine();

let interaction!: InteractionController;
const scene = mountScene(dom, graph, reveal, {
  exitFullPanel: () => interaction.exitFullPanel(),
  jumpToFullNode: (id) => interaction.jumpToFullNode(id),
});

function syncAllUi(): void {
  controls?.syncLayoutButtons();
  controls?.syncTourUI();
  syncBasisHighlights(dom, state, graph, scene.nodeEls);
}

interaction = createInteractionController({ state, dom, scene, graph, reveal, audio, onUiSync: syncAllUi });

const gesture = createGestureController({
  videoEl: dom.camBg,
  viewportEl: dom.viewport,
  state,
  interaction,
  audio,
  onTelemetry: () => controls?.syncGestureUI(),
});

controls = initControls({
  state,
  dom,
  interaction,
  gesture,
  audio,
  onThemeChange: (name) => {
    state.palette = readThemePalette();
    audio.setTheme(name, true);
  },
  onUiSync: syncAllUi,
});

// ---- Main Animation Frame Loop ----

let lastMs = 0;
let lastHudPillTxt = "";
let lastFocusHtml = "";

function frame(nowMs: number): void {
  const dt = Math.min(0.04, (nowMs - (lastMs || nowMs)) / 1000);
  lastMs = nowMs;

  const { width: viewW, height: viewH } = interaction.syncViewRect();
  const dpr = window.devicePixelRatio || 1;
  const targetW = Math.max(1, Math.round(viewW * dpr));
  const targetH = Math.max(1, Math.round(viewH * dpr));

  if (dom.bgCanvas.width !== targetW || dom.bgCanvas.height !== targetH) {
    dom.bgCanvas.width = dom.retCanvas.width = targetW;
    dom.bgCanvas.height = dom.retCanvas.height = targetH;
  }

  gesture.step(nowMs);

  const targets = computeLayoutTargets(state, graph);
  const contentBounds = getContentWorldBounds(targets);
  const { relZoom, listRails, primaryNode, growProgress, sizeBlend, centerBlend } = stepPhysics({
    dt,
    nowMs,
    viewW,
    viewH,
    targets,
    contentBounds,
    state,
    graph,
    interaction,
    audio,
  });

  if (state.dragNode && state.dragMoved) interaction.syncActiveDrag();

  const activeId = (state.dragNode && state.dragMoved ? state.dragNode.id : null) || (primaryNode && primaryNode.att > 0.48 ? primaryNode.id : null);
  if (activeId) interaction.triggerActivationWave(activeId, nowMs);
  else if (!primaryNode || primaryNode.att < 0.2) state.lastActiveId = null;

  bgCtx.setTransform(1, 0, 0, 1, 0, 0);
  bgCtx.clearRect(0, 0, targetW, targetH);
  drawBackgroundAndGuides(bgCtx, targetW, targetH, dpr, state, graph, targets);

  const showDomains = state.layout === "constellation";
  for (const d of graph.domains) {
    const el = scene.domainEls.get(d.id);
    if (!el) continue;
    el.style.display = showDomains ? "flex" : "none";
    if (showDomains) {
      el.style.left = `${Math.round(d.x * state.cam.zoom + state.cam.panX)}px`;
      el.style.top = `${Math.round(d.y * state.cam.zoom + state.cam.panY)}px`;
    }
  }

  renderEdges(dom, scene.relPillEls, state, graph, activeId, primaryNode, viewW, viewH, relZoom, listRails, nowMs, audio, interaction.panForX);

  const visibleCount = syncCardDom(activeId, viewW, viewH, growProgress, sizeBlend, centerBlend, nowMs);
  reveal.step(nowMs);

  drawReticle(retCtx, targetW, targetH, dpr, state, graph.nodeMap, primaryNode, relZoom, nowMs);
  syncHudTelemetry(primaryNode, relZoom, visibleCount);

  requestAnimationFrame(frame);
}

function syncCardDom(
  activeId: string | null,
  viewW: number,
  viewH: number,
  growProgress: number,
  sizeBlend: number,
  centerBlend: number,
  nowMs: number,
): number {
  const inSpectra = isSpectra(state.layout);
  const activeNbrs = activeId ? (graph.neighbors.get(activeId) ?? null) : null;
  const bgNodeOpacity = 1 - smoothstep((state.fullBlend - 0.12) / 0.65);
  let visibleCount = 0;

  for (const n of graph.nodes) {
    const card = scene.nodeEls.get(n.id);
    if (!card) continue;
    const { el } = card;
    const isImmersing = state.immersionNodeId === n.id && growProgress > 0.001;
    const w = Math.round(n.curW);
    const h = Math.round(n.curH);
    const x = Math.round(n.sx - w / 2);
    const y = Math.round(n.sy - h / 2);

    if (!isImmersing && (bgNodeOpacity < 0.02 || x + w < -50 || x > viewW + 50 || y + h < -50 || y > viewH + 50)) {
      if (card.vis !== false) {
        el.style.display = "none";
        card.vis = false;
        reveal.resetCard(n);
      }
      continue;
    }

    visibleCount++;
    if (card.vis !== true) {
      el.style.display = "block";
      card.vis = true;
    }

    const geoKey = `${x},${y},${w},${h}`;
    if (card.geo !== geoKey) {
      el.style.transform = `translate3d(${x}px, ${y}px, 0)`;
      if (card.w !== w) {
        card.w = w;
        el.style.width = `${w}px`;
      }
      if (card.h !== h) {
        card.h = h;
        el.style.height = `${h}px`;
      }
      card.geo = geoKey;
    }

    const depthFade = inSpectra && !isImmersing ? 0.66 + 0.34 * (1 - (n.listDepthT ?? 0) * 0.65) : 1;
    const opStr = isImmersing ? "1" : (bgNodeOpacity * depthFade).toFixed(3);
    if (card.op !== opStr) {
      card.op = opStr;
      el.style.opacity = opStr;
    }

    const peStr = !isImmersing && state.fullBlend > 0.35 ? "none" : "auto";
    if (card.pe !== peStr) {
      card.pe = peStr;
      el.style.pointerEvents = peStr;
    }

    const zSortBoost = n.sortVel && n.sortVel < -4 ? 14 : 0;
    const zStr = isImmersing ? "109" : state.dragNode === n && state.dragMoved ? "108" : n.isBlooming ? "96" : String(Math.round(10 + n.att * 82 + zSortBoost));
    if (card.z !== zStr) {
      card.z = zStr;
      el.style.zIndex = zStr;
    }

    const attStr = n.att.toFixed(3);
    if (card.att !== attStr) {
      card.att = attStr;
      el.style.setProperty("--att", attStr);
    }

    const surgeStr = n.surge.toFixed(3);
    if (card.surge !== surgeStr) {
      card.surge = surgeStr;
      el.style.setProperty("--surge", surgeStr);
    }

    const isPrim = n.id === activeId || isImmersing;
    if (card.prim !== isPrim) {
      card.prim = isPrim;
      el.classList.toggle("is-primary", isPrim);
    }
    const isNbr = Boolean(activeNbrs && activeNbrs.has(n.id));
    if (card.nbr !== isNbr) {
      card.nbr = isNbr;
      el.classList.toggle("is-neighbor", isNbr);
    }
    const isBloom = Boolean(n.isBlooming);
    if (card.bloom !== isBloom) {
      card.bloom = isBloom;
      el.classList.toggle("is-bloom", isBloom);
    }
    const isFull = isImmersing && (inSpectra ? centerBlend > 0.92 : sizeBlend > 0.92);
    if (card.full !== isFull) {
      card.full = isFull;
      el.classList.toggle("is-fullscreen-panel", isFull);
    }

    reveal.syncNode(n, w, h, nowMs);
  }
  return visibleCount;
}

function syncHudTelemetry(primaryNode: ConceptNode | null, relZoom: number, visibleCount: number): void {
  const hudTxt = state.fullBlend > 0.65 ? `FULL · ${Math.round(relZoom * 100)}%` : `${LAYOUT_NAMES[state.layout]} · ${Math.round(relZoom * 100)}%`;
  if (lastHudPillTxt !== hudTxt) {
    lastHudPillTxt = hudTxt;
    dom.hudLayoutPill.textContent = hudTxt;
  }
  controls?.syncZoomUI(relZoom);

  const focusNode = (state.dragNode && state.dragMoved ? state.dragNode : null) || (primaryNode && primaryNode.att > 0.42 ? primaryNode : null);
  const nextFocusHtml = focusNode
    ? `<span ${focusNode.tension ? 'style="color:var(--tension);font-weight:600"' : 'class="k"'}>${state.dragNode === focusNode && state.dragMoved ? "DRAG" : state.lockedNodeId === focusNode.id ? "PIN" : focusNode.kind} · ${focusNode.id}</span><span>${focusNode.title}</span><span style="color:var(--fg-muted)">${focusNode.basisEq}</span>`
    : `<span class="k">${LAYOUT_NAMES[state.layout]}</span><span style="color:var(--fg-muted)">${visibleCount} / ${graph.nodes.length} CONCEPTS IN VIEW</span>`;
  if (lastFocusHtml !== nextFocusHtml) {
    lastFocusHtml = nextFocusHtml;
    dom.focusLine.innerHTML = nextFocusHtml;
  }

  const vu = audio.getVuLevels();
  for (let b = 0; b < dom.hudVuBars.length; b++) {
    dom.hudVuBars[b].style.height = `${Math.max(2, Math.round(2 + vu[b] * 7))}px`;
  }
}

// ---- Boot ----

syncAllUi();
controls.syncAudioUI();
controls.syncGestureUI();
new ResizeObserver(() => interaction.fitWorld(true)).observe(dom.viewport);
interaction.fitWorld(true);
requestAnimationFrame(frame);

// ---- State & DOM Factories ----

function createInitialState(edgeCount: number): AppState {
  return {
    layout: "constellation",
    activeBasis: -1,
    sunburstCenterId: "HF-02",
    lensRadius: 162,
    attSpeed: 17,
    tourEnabled: false,

    view: { left: 0, top: 0, width: 480, height: 780 },
    cam: { panX: 0, panY: 0, zoom: 1, baseScale: 1, targetZoom: 1, targetPanX: 0, targetPanY: 0 },
    lens: { x: 240, y: 320, tx: 240, ty: 320, strength: 0, targetStrength: 0 },
    zoomPivot: { x: 240, y: 320 },
    palette: readThemePalette(),

    pointerInside: false,
    pointerSource: null,
    activePressSource: null,
    panning: false,
    panLast: { x: 0, y: 0 },
    spaceHeld: false,
    spaceUsedForPan: false,

    lockedNodeId: null,
    listActiveId: null,
    immersionNodeId: null,
    hoveredNodeId: null,
    zoomFocusId: null,
    zoomFocusUntil: 0,
    zoomPtr: { x: 0, y: 0 },
    fullBlend: 0,
    wasImmersed: false,

    lastActiveId: null,
    activeSinceMs: 0,
    edgeFlashed: new Uint8Array(edgeCount),

    prevFluidRank: -1,
    layoutChangedMs: 0,
    basisChangedMs: 0,

    dragNode: null,
    dragStartPtr: { x: 0, y: 0 },
    dragOffset: { x: 0, y: 0 },
    dragMoved: false,
    gridCustomOrder: null,
    spectraCustomOrder: null,
    sunburstOrbits: new Map(),
    dragGridSlot: null,
    dragSpectraSlot: -1,
    dragSunburstSnap: null,

    gesture: {
      running: false,
      zoomSide: "left",
      skeletonVisible: false,
      maxZoom: 5.2,
      pinchDown: 0.5,
      smoothing: 3.0,
      status: "Standby",
      error: null,
      fps: 0,
      latencyMs: 0,
      handPresent: false,
      zoomHand: {
        present: false,
        x: 160,
        y: 320,
        tipThumb: { x: 145, y: 330 },
        tipIndex: { x: 175, y: 310 },
        committedOpen: 0,
        zoomDir: 0,
        targetNodeId: null,
      },
      actHand: {
        present: false,
        x: 320,
        y: 320,
        pinched: false,
        pinchRatio: 1.2,
      },
      projectedHands: [],
    },
  };
}

function collectDom(): DomRefs {
  const byId = <T extends Element>(id: string): T => {
    const el = document.getElementById(id);
    if (!el) throw new Error(`Missing required element #${id}`);
    return el as unknown as T;
  };
  return {
    viewport: byId<HTMLElement>("viewport"),
    camBg: byId<HTMLVideoElement>("cam-bg"),
    bgCanvas: byId<HTMLCanvasElement>("bg-canvas"),
    retCanvas: byId<HTMLCanvasElement>("reticle-canvas"),
    domainLayer: byId<HTMLDivElement>("domain-layer"),
    edgesSvg: byId<SVGSVGElement>("edges-svg"),
    edgeLabelsLayer: byId<HTMLDivElement>("edge-labels-layer"),
    nodesLayer: byId<HTMLDivElement>("nodes-layer"),

    hudLayoutPill: byId<HTMLSpanElement>("hud-layout-pill"),
    hudMenuPill: byId<HTMLButtonElement>("hud-menu-pill"),
    railBackdrop: byId<HTMLDivElement>("rail-backdrop"),
    focusLine: byId<HTMLDivElement>("focus-line"),
    hudGesturePill: byId<HTMLButtonElement>("hud-gesture-pill"),
    hudGestureTxt: byId<HTMLSpanElement>("hud-gesture-txt"),
    hudPackPill: byId<HTMLButtonElement>("hud-pack-pill"),
    hudPackTxt: byId<HTMLSpanElement>("hud-pack-txt"),
    hudAudioPill: byId<HTMLButtonElement>("hud-audio-pill"),
    hudAudioTxt: byId<HTMLSpanElement>("hud-audio-txt"),
    hudVuBars: Array.from(document.querySelectorAll<HTMLElement>("#hud-vu i")),

    gestureToggle: byId<HTMLButtonElement>("gesture-toggle"),
    gestureIcon: byId<HTMLSpanElement>("gesture-icon"),
    gestureLabel: byId<HTMLSpanElement>("gesture-label"),
    gestureHint: byId<HTMLSpanElement>("gesture-hint"),
    gestureTelemetry: byId<HTMLDivElement>("gesture-telemetry"),
    gestureConfig: byId<HTMLDivElement>("gesture-config"),
    gestureStatus: byId<HTMLSpanElement>("gesture-status"),
    gestureReadout: byId<HTMLSpanElement>("gesture-readout"),
    gestureSwap: byId<HTMLButtonElement>("gesture-swap"),
    gestureSkeleton: byId<HTMLButtonElement>("gesture-skeleton"),
    camDimSlider: byId<HTMLInputElement>("cam-dim-slider"),
    camDimVal: byId<HTMLSpanElement>("cam-dim-val"),

    basisGroup: byId<HTMLDivElement>("basis-group"),
    basisHint: byId<HTMLSpanElement>("basis-hint"),
    layoutBtns: Array.from(document.querySelectorAll<HTMLButtonElement>("[data-layout]")),
    basisBtns: Array.from(document.querySelectorAll<HTMLButtonElement>("[data-basis]")),
    themeBtns: Array.from(document.querySelectorAll<HTMLButtonElement>("[data-theme-set]")),
    zoomSlider: byId<HTMLInputElement>("zoom-slider"),
    zoomVal: byId<HTMLSpanElement>("zoom-val"),

    soundPackHint: byId<HTMLSpanElement>("sound-pack-hint"),
    audioConfig: byId<HTMLDivElement>("audio-config"),
    packBtns: Array.from(document.querySelectorAll<HTMLButtonElement>("[data-sound-pack]")),
    audioToggle: byId<HTMLButtonElement>("audio-toggle"),
    audioIcon: byId<HTMLSpanElement>("audio-icon"),
    audioLabel: byId<HTMLSpanElement>("audio-label"),
    sfxTestBtn: byId<HTMLButtonElement>("sfx-test-btn"),
    volSlider: byId<HTMLInputElement>("vol-slider"),
    volVal: byId<HTMLSpanElement>("vol-val"),

    tourToggle: byId<HTMLButtonElement>("tour-toggle"),
    tourIcon: byId<HTMLSpanElement>("tour-icon"),
    tourLabel: byId<HTMLSpanElement>("tour-label"),
    radSlider: byId<HTMLInputElement>("rad-slider"),
    radVal: byId<HTMLSpanElement>("rad-val"),
    dampSlider: byId<HTMLInputElement>("damp-slider"),
    dampVal: byId<HTMLSpanElement>("damp-val"),

    resetBtn: byId<HTMLButtonElement>("reset-btn"),
    cleanBtn: byId<HTMLButtonElement>("clean-btn"),
    restoreRailBtn: byId<HTMLButtonElement>("restore-rail"),
    fullBtn: byId<HTMLButtonElement>("full-btn"),
  };
}
