import { describe, expect, it } from "vitest";
import { BASIS, LAYOUTS, createGraphData, cosineSim } from "./data.ts";
import { computeBoundedPan, computeLayoutTargets, getContentWorldBounds, getSpectraRails, nodeMetric } from "./layouts.ts";
import type { AppState } from "./types.ts";

function makeMinimalState(overrides: Partial<AppState> = {}): AppState {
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
    palette: {
      accentRgb: "56, 232, 255",
      tensionRgb: "255, 77, 61",
      inflowRgb: "122, 168, 255",
      gridRgb: "162, 194, 230",
      border: "#192330",
      borderStrong: "#2d3f56",
    },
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
    edgeFlashed: new Uint8Array(0),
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
      actHand: { present: false, x: 320, y: 320, pinched: false, pinchRatio: 1.2 },
      projectedHands: [],
    },
    ...overrides,
  };
}

describe("HELIOS graph & layout engine", () => {
  it("builds a consistent 5D concept graph with valid edges and basis projections", () => {
    const graph = createGraphData();
    expect(graph.nodes).toHaveLength(26);
    expect(graph.edges).toHaveLength(38);
    expect(graph.domains).toHaveLength(5);

    for (const [a, b] of graph.edges) {
      expect(graph.nodeMap.has(a)).toBe(true);
      expect(graph.nodeMap.has(b)).toBe(true);
    }

    for (const node of graph.nodes) {
      expect(node.v).toHaveLength(BASIS.length);
      expect(node.sigma).toBeGreaterThan(0);
      expect(node.sigma).toBeLessThanOrEqual(0.99);
      expect(node.basisEq).toContain(BASIS[node.domIdx].sym);
    }

    expect(cosineSim([1, 0, 0, 0, 0], [1, 0, 0, 0, 0])).toBeCloseTo(1, 5);
    expect(cosineSim([1, 0, 0, 0, 0], [0, 1, 0, 0, 0])).toBeCloseTo(0, 5);
  });

  it("computes valid layout targets across all 4 layouts", () => {
    const graph = createGraphData();
    for (const layout of LAYOUTS) {
      const state = makeMinimalState({ layout });
      const targets = computeLayoutTargets(state, graph);
      expect(targets.size).toBe(graph.nodes.length);

      const bounds = getContentWorldBounds(targets);
      expect(bounds.w).toBeGreaterThan(0);
      expect(bounds.h).toBeGreaterThan(0);

      const pan = computeBoundedPan(0, 0, 1, 1, layout, 480, 780, bounds, graph.nodes.length);
      expect(Number.isFinite(pan.panX)).toBe(true);
      expect(Number.isFinite(pan.panY)).toBe(true);
    }
  });

  it("sorts spectra rows in descending order of active basis score", () => {
    const graph = createGraphData();
    const state = makeMinimalState({ layout: "spectra", activeBasis: 2 });
    const targets = computeLayoutTargets(state, graph);

    const ranked = [...graph.nodes].sort((a, b) => (targets.get(a.id)!.rank ?? 0) - (targets.get(b.id)!.rank ?? 0));
    for (let i = 1; i < ranked.length; i++) {
      expect(nodeMetric(ranked[i - 1], 2)).toBeGreaterThanOrEqual(nodeMetric(ranked[i], 2));
    }

    const rails = getSpectraRails(480, 780, 1.0, 0, 0, graph.nodes.length);
    expect(rails.cardW).toBeGreaterThanOrEqual(196);
    expect(rails.budget).toBeGreaterThan(0);
  });
});
