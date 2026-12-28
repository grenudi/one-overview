// =========================================================================
// Pure Spatial Layout Engines, Spectra Rail Geometry & Camera Bounds
// =========================================================================

import { TOUR_PATH, WORLD_H, WORLD_W } from "./data.ts";
import type { AppState, CameraState, ConceptNode, GraphData, LayoutId, LayoutTarget, Point2D, SpectraRails, WorldBounds } from "./types.ts";

export const SUNBURST_RINGS: readonly (readonly [rx: number, ry: number, label: string])[] = [
  [134, 152, "1 Hop · Direct"],
  [198, 266, "2 Hops · Indirect"],
  [206, 344, "3 Hops · Peripheral"],
];

export const GRID_COLS = 3;
export const GRID_COL_W = 148;
export const GRID_ROW_H = 82;
export const GRID_START_X = 92;
export const GRID_START_Y = 64;

export const SPECTRA_BASE_H = 19;
export const SPECTRA_GAP = 3;
export const SPECTRA_HEADER_H = 26;

export const isSpectra = (layout: LayoutId): boolean => layout === "spectra";
export const supportsBasisSort = (layout: LayoutId): boolean => layout === "grid" || layout === "spectra";
export const clamp = (v: number, lo: number, hi: number): number => Math.max(lo, Math.min(hi, v));
export const clamp01 = (v: number): number => Math.max(0, Math.min(1, v));
export const relZoomOf = (cam: CameraState, useTarget = false): number => (useTarget ? cam.targetZoom : cam.zoom) / Math.max(0.01, cam.baseScale);

export function smoothstep(x: number): number {
  const c = clamp01(x);
  return c * c * (3 - 2 * c);
}

export function nodeMetric(node: ConceptNode, activeBasis: number): number {
  return activeBasis < 0 ? node.sigma : node.v[activeBasis];
}

export function computeLayoutTargets(state: AppState, graph: GraphData): Map<string, LayoutTarget> {
  const { nodes, nodeMap, adjList } = graph;
  const targets = new Map<string, LayoutTarget>();

  if (state.layout === "constellation") {
    for (const n of nodes) {
      targets.set(n.id, { wx: n.customX, wy: n.customY, listRow: false, deck: n.deck });
    }
    return targets;
  }

  if (state.layout === "sunburst") {
    const hops = bfsHops(state.sunburstCenterId, adjList);
    const rings: [ConceptNode[], ConceptNode[], ConceptNode[]] = [[], [], []];
    for (const n of nodes) {
      const h = hops.get(n.id) ?? 3;
      if (h === 0) continue;
      rings[Math.min(2, h - 1)].push(n);
    }

    const cx = WORLD_W / 2;
    const cy = WORLD_H / 2;
    targets.set(state.sunburstCenterId, { wx: cx, wy: cy, listRow: false, ring: 0 });

    const phases = [0, 0.25, 0.5];
    for (let rIdx = 0; rIdx < 3; rIdx++) {
      const arr = rings[rIdx];
      const [rx, ry] = SUNBURST_RINGS[rIdx];
      const len = Math.max(1, arr.length);
      for (let i = 0; i < arr.length; i++) {
        const id = arr[i].id;
        const custom = state.sunburstOrbits.get(id);
        if (custom) {
          const [crx, cry] = SUNBURST_RINGS[custom.ring - 1];
          targets.set(id, {
            wx: cx + Math.cos(custom.angle) * crx,
            wy: cy + Math.sin(custom.angle) * cry,
            listRow: false,
            ring: custom.ring,
          });
        } else {
          const ang = (i / len) * Math.PI * 2 - Math.PI / 2 + phases[rIdx];
          targets.set(id, {
            wx: cx + Math.cos(ang) * rx,
            wy: cy + Math.sin(ang) * ry,
            listRow: false,
            ring: rIdx + 1,
          });
        }
      }
    }
    return targets;
  }

  if (state.layout === "grid") {
    const sorted = state.gridCustomOrder
      ? state.gridCustomOrder.map((id) => nodeMap.get(id)!)
      : [...nodes].sort((a, b) => nodeMetric(b, state.activeBasis) - nodeMetric(a, state.activeBasis) || b.sigma - a.sigma);
    for (let i = 0; i < sorted.length; i++) {
      const col = i % GRID_COLS;
      const row = Math.floor(i / GRID_COLS);
      targets.set(sorted[i].id, {
        wx: GRID_START_X + col * GRID_COL_W,
        wy: GRID_START_Y + row * GRID_ROW_H,
        listRow: false,
        col,
        row,
        rank: i,
      });
    }
    return targets;
  }

  // Spectra: basis-ranked conserved-height fluid column
  const sorted = state.spectraCustomOrder
    ? state.spectraCustomOrder.map((id) => nodeMap.get(id)!)
    : [...nodes].sort((a, b) => nodeMetric(b, state.activeBasis) - nodeMetric(a, state.activeBasis));
  for (let i = 0; i < sorted.length; i++) {
    targets.set(sorted[i].id, {
      wx: WORLD_W / 2,
      wy: 44 + i * 27.5,
      listRow: true,
      rank: i,
      score: nodeMetric(sorted[i], state.activeBasis),
    });
  }
  return targets;
}

function computeSpectraBudget(relZoom: number, viewH: number, nodeCount: number): number {
  const basePack = nodeCount * SPECTRA_BASE_H + (nodeCount - 1) * SPECTRA_GAP;
  const baseBudget = clamp(Math.round(viewH - SPECTRA_HEADER_H - basePack - 20), 156, 218);
  if (relZoom <= 1.0) {
    const tOut = clamp01((relZoom - 0.65) / 0.35);
    return baseBudget * (0.28 + 0.72 * tOut);
  }
  const maxBudget = Math.max(baseBudget + 260, viewH - SPECTRA_BASE_H);
  return Math.min(maxBudget, baseBudget + (relZoom - 1.0) * 240);
}

export function getSpectraRails(viewW: number, viewH: number, relZoom: number, fullBlendVal: number, panYVal: number, nodeCount: number): SpectraRails {
  const vis = 1 - smoothstep((fullBlendVal - 0.05) / 0.6);
  const railW = Math.round(Math.min(118, Math.max(74, viewW * 0.115)));
  const gapLR = 8;
  const cardW = Math.round(Math.min(436, Math.max(196, viewW - railW * 2 - gapLR * 2 - 16)));
  const totalW = railW * 2 + gapLR * 2 + cardW;

  const leftRailX = Math.round((viewW - totalW) / 2);
  const leftSpineX = leftRailX + railW;
  const cardLeft = leftSpineX + gapLR;
  const colCenterX = cardLeft + cardW / 2;
  const cardRight = cardLeft + cardW;
  const rightX = cardRight + gapLR;
  const rightEdgeX = rightX + railW;

  const budget = computeSpectraBudget(relZoom, viewH, nodeCount);
  const basePack = nodeCount * SPECTRA_BASE_H + (nodeCount - 1) * SPECTRA_GAP;
  const totalH = basePack + budget;
  const centeredTop = SPECTRA_HEADER_H + (viewH - SPECTRA_HEADER_H - totalH) / 2;
  const listTop = centeredTop + panYVal;
  const listBottom = listTop + totalH;
  const headerTop = Math.max(0, Math.round(listTop - SPECTRA_HEADER_H));

  return {
    leftW: railW,
    rightW: railW,
    leftRailX,
    leftSpineX,
    cardLeft,
    cardRight,
    cardW,
    colCenterX,
    rightX,
    rightEdgeX,
    totalW,
    budget,
    totalH,
    centeredTop,
    listTop,
    listBottom,
    headerTop,
    vis,
  };
}

export function getContentWorldBounds(targets: Map<string, LayoutTarget>): WorldBounds {
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const t of targets.values()) {
    if (t.wx < minX) minX = t.wx;
    if (t.wx > maxX) maxX = t.wx;
    if (t.wy < minY) minY = t.wy;
    if (t.wy > maxY) maxY = t.wy;
  }
  minX -= 68;
  maxX += 68;
  minY -= 36;
  maxY += 36;
  return { minX, maxX, minY, maxY, cx: (minX + maxX) / 2, cy: (minY + maxY) / 2, w: maxX - minX, h: maxY - minY };
}

export function computeBoundedPan(
  panX: number,
  panY: number,
  z: number,
  baseScale: number,
  layout: LayoutId,
  viewW: number,
  viewH: number,
  bounds: WorldBounds | null,
  nodeCount: number,
): { panX: number; panY: number; idealX: number; idealY: number } {
  const relZ = z / Math.max(0.01, baseScale);
  const pad = 22;

  if (isSpectra(layout)) {
    const r = getSpectraRails(viewW, viewH, relZ, 0, 0, nodeCount);
    let outY = 0;
    const availH = viewH - SPECTRA_HEADER_H - 18;
    if (relZ > 1.03 && r.totalH > availH) {
      const maxOffY = (r.totalH - availH) / 2;
      outY = clamp(panY, -maxOffY, maxOffY);
    }
    return { panX: 0, panY: outY, idealX: 0, idealY: 0 };
  }

  const b = bounds!;
  const contentW = b.w * z;
  const contentH = b.h * z;
  const idealX = viewW / 2 - b.cx * z;
  const idealY = viewH / 2 - b.cy * z;

  const outX = relZ <= 1.03 || contentW <= viewW - pad * 2 ? idealX : clamp(panX, viewW - pad - b.maxX * z, pad - b.minX * z);
  const outY = relZ <= 1.03 || contentH <= viewH - pad * 2 ? idealY : clamp(panY, viewH - pad - b.maxY * z, pad - b.minY * z);

  return { panX: outX, panY: outY, idealX, idealY };
}

export function clampCardToViewport(tx: number, ty: number, w: number, h: number, padL: number, padR: number, padT: number, padB: number): [number, number] {
  const cx = w >= padR - padL ? (padL + padR) / 2 : clamp(tx, padL + w / 2, padR - w / 2);
  const cy = h >= padB - padT ? (padT + padB) / 2 : clamp(ty, padT + h / 2, padB - h / 2);
  return [cx, cy];
}

export function sampleTour(
  nowMs: number,
  targets: Map<string, LayoutTarget>,
  cam: CameraState,
  nodeCount: number,
  listRails: SpectraRails | null = null,
): Point2D {
  const len = TOUR_PATH.length;
  const raw = (nowMs / 2900) % len;
  const i = Math.floor(raw);
  const j = (i + 1) % len;
  const f = raw - i;
  let u = 0;
  if (f > 0.5) {
    const g = (f - 0.5) / 0.5;
    u = g * g * g * (g * (g * 6 - 15) + 10);
  }
  const a = targets.get(TOUR_PATH[i])!;
  const b = targets.get(TOUR_PATH[j])!;
  if (listRails) {
    const fracA = ((a.rank ?? 0) + 0.5) / nodeCount;
    const fracB = ((b.rank ?? 0) + 0.5) / nodeCount;
    return { x: listRails.colCenterX, y: listRails.listTop + (fracA * (1 - u) + fracB * u) * listRails.totalH };
  }
  return {
    x: (a.wx * (1 - u) + b.wx * u) * cam.zoom + cam.panX,
    y: (a.wy * (1 - u) + b.wy * u) * cam.zoom + cam.panY,
  };
}

// ---- Low-level Pure Graph Helper ----

function bfsHops(startId: string, adjList: Map<string, string[]>): Map<string, number> {
  const dist = new Map<string, number>([[startId, 0]]);
  const q: string[] = [startId];
  while (q.length) {
    const cur = q.shift()!;
    const d = dist.get(cur) ?? 0;
    for (const nxt of adjList.get(cur) ?? []) {
      if (!dist.has(nxt)) {
        dist.set(nxt, d + 1);
        q.push(nxt);
      }
    }
  }
  return dist;
}
