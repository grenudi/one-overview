// =========================================================================
// Optical Lens Reticle & Dual-Mouse Diegetic Gesture HUD (#reticle-canvas)
// Decoupled from world background & conduit rendering so gesture UI changes
// stay isolated to a single focused module.
// =========================================================================

import { clamp01, isSpectra } from "./layouts.ts";
import type { AppState, ConceptNode, GestureState, Point2D, ThemePalette } from "./types.ts";

const HAND_BONES: readonly (readonly [number, number])[] = [
  [0, 1],
  [1, 2],
  [2, 3],
  [3, 4],
  [0, 5],
  [5, 6],
  [6, 7],
  [7, 8],
  [5, 9],
  [9, 10],
  [10, 11],
  [11, 12],
  [9, 13],
  [13, 14],
  [14, 15],
  [15, 16],
  [13, 17],
  [0, 17],
  [17, 18],
  [18, 19],
  [19, 20],
];

const THUMB_INDEX_BONES: readonly (readonly [number, number])[] = [
  [1, 2],
  [2, 3],
  [3, 4],
  [5, 6],
  [6, 7],
  [7, 8],
];

const PINCH_RUNGS: readonly (readonly [number, number])[] = [
  [2, 6],
  [3, 7],
];

export function drawReticle(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  dpr: number,
  state: AppState,
  nodeMap: Map<string, ConceptNode>,
  primaryNode: ConceptNode | null,
  relZoom: number,
  nowMs: number,
): void {
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, w, h);

  const { lens, palette, fullBlend, dragNode, gesture } = state;
  const rgb = primaryNode && primaryNode.tension && primaryNode.att > 0.5 ? palette.tensionRgb : palette.accentRgb;
  const px1 = Math.max(1, Math.round(dpr));

  if (gesture.running && gesture.skeletonVisible && gesture.projectedHands.length) {
    drawHandSkeletons(ctx, dpr, px1, palette, gesture);
  }

  const op = lens.strength * (1 - fullBlend);
  const lockedCard = dragNode || (primaryNode && primaryNode.att > 0.4 ? primaryNode : null);
  if (op >= 0.02 && !isSpectra(state.layout)) {
    drawOpticalLensRing(ctx, dpr, px1, lens.x, lens.y, state.lensRadius, op, rgb, primaryNode, lockedCard, dragNode, nowMs, gesture.actHand.present);
  }

  if (gesture.running && gesture.zoomHand.present && gesture.zoomHand.targetNodeId && fullBlend < 0.35) {
    const zTarget = nodeMap.get(gesture.zoomHand.targetNodeId);
    if (zTarget && zTarget.inited && zTarget !== lockedCard) {
      drawCardBrackets(ctx, dpr, zTarget, palette.inflowRgb, 0.72 * (1 - fullBlend));
    }
  }

  if (gesture.running && gesture.zoomHand.present) drawZoomReticle(ctx, w, dpr, px1, palette, gesture, relZoom);
  if (gesture.running && gesture.actHand.present) drawActReticle(ctx, w, dpr, px1, rgb, palette, state);
}

// ---- Low-Level Reticle & Dual-Mouse Affordance Primitives ----

function drawOpticalLensRing(
  ctx: CanvasRenderingContext2D,
  dpr: number,
  px1: number,
  lx: number,
  ly: number,
  lensRadius: number,
  op: number,
  rgb: string,
  primaryNode: ConceptNode | null,
  targetNode: ConceptNode | null,
  dragNode: ConceptNode | null,
  nowMs: number,
  actActive: boolean,
): void {
  const theme = document.documentElement.dataset.theme;
  const cx = Math.round(lx * dpr);
  const cy = Math.round(ly * dpr);
  const r = Math.round(lensRadius * dpr);
  const ringOp = actActive ? op * 0.42 : op;

  ctx.save();
  ctx.lineWidth = px1;

  if (theme === "elite") {
    ctx.strokeStyle = `rgba(${rgb}, ${(0.32 * ringOp).toFixed(3)})`;
    for (const base of [0, Math.PI]) {
      ctx.beginPath();
      ctx.arc(cx, cy, r, base - 0.76, base + 0.76);
      ctx.stroke();
    }
    ctx.strokeStyle = `rgba(${rgb}, ${(0.44 * ringOp).toFixed(3)})`;
    for (let deg = -36; deg <= 36; deg += 12) {
      const a = (deg * Math.PI) / 180;
      const tick = deg === 0 ? 8 * dpr : 3.5 * dpr;
      for (const side of [0, Math.PI]) {
        const ang = a + side;
        ctx.beginPath();
        ctx.moveTo(cx + Math.cos(ang) * (r - tick), cy + Math.sin(ang) * (r - tick));
        ctx.lineTo(cx + Math.cos(ang) * r, cy + Math.sin(ang) * r);
        ctx.stroke();
      }
    }
  } else if (theme === "nasapunk") {
    const half = Math.round(r * 0.85);
    ctx.strokeStyle = `rgba(${rgb}, ${(0.34 * ringOp).toFixed(3)})`;
    drawCornerBrackets(ctx, cx - half, cy - half, half * 2, half * 2, Math.round(20 * dpr));
    const sw = Math.round(half * 0.68);
    const sy = cy + half;
    ctx.strokeStyle = `rgba(${rgb}, ${(0.24 * ringOp).toFixed(3)})`;
    ctx.beginPath();
    ctx.moveTo(cx - sw, sy);
    ctx.lineTo(cx + sw, sy);
    for (let i = -4; i <= 4; i++) {
      const tx = cx + Math.round((i / 4) * sw);
      ctx.moveTo(tx, sy - (i === 0 ? 6 : 3) * dpr);
      ctx.lineTo(tx, sy);
    }
    ctx.stroke();
  } else {
    ctx.strokeStyle = `rgba(${rgb}, ${(0.24 * ringOp).toFixed(3)})`;
    for (let q = 0; q < 4; q++) {
      ctx.beginPath();
      ctx.arc(cx, cy, r, q * (Math.PI / 2) + 0.28, (q + 1) * (Math.PI / 2) - 0.28);
      ctx.stroke();
    }
    ctx.strokeStyle = `rgba(${rgb}, ${(0.34 * ringOp).toFixed(3)})`;
    ctx.beginPath();
    for (let deg = 0; deg < 360; deg += 15) {
      const rad = (deg * Math.PI) / 180;
      const major = deg % 90 === 0;
      const inner = r - (major ? 6 : 2.5) * dpr;
      const outer = r + (major ? 2 : 0) * dpr;
      ctx.moveTo(cx + Math.cos(rad) * inner, cy + Math.sin(rad) * inner);
      ctx.lineTo(cx + Math.cos(rad) * outer, cy + Math.sin(rad) * outer);
    }
    ctx.stroke();
    if (primaryNode && primaryNode.att > 0.4) {
      const rot = (nowMs * 0.0004) % (Math.PI * 2);
      ctx.strokeStyle = `rgba(${rgb}, ${(0.36 * primaryNode.att * ringOp).toFixed(3)})`;
      for (const off of [0, Math.PI]) {
        ctx.beginPath();
        ctx.arc(cx, cy, r * 0.94, rot + off, rot + off + 0.48);
        ctx.stroke();
      }
    }
  }

  if (!actActive) drawCrosshair(ctx, cx, cy, Math.round(4 * dpr), px1, `rgba(${rgb}, ${(0.64 * op).toFixed(3)})`);
  if (targetNode) drawCardBrackets(ctx, dpr, targetNode, rgb, 0.84 * (dragNode ? 0.95 : ((targetNode.att - 0.4) / 0.6) * op));

  ctx.restore();
}

function drawZoomReticle(
  ctx: CanvasRenderingContext2D,
  canvasW: number,
  dpr: number,
  px1: number,
  palette: ThemePalette,
  gesture: GestureState,
  relZoom: number,
): void {
  const zh = gesture.zoomHand;
  const cx = Math.round(zh.x * dpr);
  const cy = Math.round(zh.y * dpr);
  const open = clamp01(zh.committedOpen);
  const pct = Math.round(open * 100);
  const atStop = open <= 0.005 || open >= 0.995;
  const rgb = atStop || zh.zoomDir !== 0 ? palette.accentRgb : palette.inflowRgb;
  const zoomTag = gesture.zoomSide === "left" ? "L" : "R";

  ctx.save();

  // Live thumb–index caliper span + tip dots
  const tx0 = zh.tipThumb.x * dpr;
  const ty0 = zh.tipThumb.y * dpr;
  const tx1 = zh.tipIndex.x * dpr;
  const ty1 = zh.tipIndex.y * dpr;
  ctx.strokeStyle = `rgba(${rgb}, 0.52)`;
  ctx.lineWidth = Math.max(1, Math.round(1.25 * dpr));
  ctx.setLineDash([3 * dpr, 3 * dpr]);
  ctx.beginPath();
  ctx.moveTo(tx0, ty0);
  ctx.lineTo(tx1, ty1);
  ctx.stroke();
  ctx.setLineDash([]);

  ctx.fillStyle = `rgba(${rgb}, 0.92)`;
  for (const [x, y] of [
    [tx0, ty0],
    [tx1, ty1],
  ] as const) {
    ctx.beginPath();
    ctx.arc(x, y, 3.5 * dpr, 0, Math.PI * 2);
    ctx.fill();
  }

  // Expanding optical zoom aperture (0% -> 100%) + end-stop calibration ticks
  const apR = (16 + open * 42) * dpr;
  ctx.strokeStyle = `rgba(${palette.gridRgb}, 0.22)`;
  ctx.lineWidth = px1;
  ctx.beginPath();
  ctx.arc(cx, cy, apR, 0, Math.PI * 2);
  ctx.stroke();

  const startAng = -Math.PI * 0.75;
  const sweepSpan = Math.PI * 1.5;
  ctx.strokeStyle = `rgba(${rgb}, 0.9)`;
  ctx.lineWidth = Math.max(1, Math.round(1.85 * dpr));
  ctx.beginPath();
  ctx.arc(cx, cy, apR, startAng, startAng + sweepSpan * Math.max(0.02, open));
  ctx.stroke();

  ctx.strokeStyle = `rgba(${palette.gridRgb}, 0.55)`;
  ctx.lineWidth = px1;
  ctx.beginPath();
  for (const ang of [startAng, startAng + sweepSpan]) {
    ctx.moveTo(cx + Math.cos(ang) * (apR - 4 * dpr), cy + Math.sin(ang) * (apR - 4 * dpr));
    ctx.lineTo(cx + Math.cos(ang) * (apR + 4 * dpr), cy + Math.sin(ang) * (apR + 4 * dpr));
  }
  ctx.stroke();

  drawCrosshair(ctx, cx, cy, Math.round(6.5 * dpr), Math.max(1, Math.round(1.3 * dpr)), `rgba(${rgb}, 0.95)`);

  const dir = zh.zoomDir > 0 ? " ▲" : zh.zoomDir < 0 ? " ▼" : "";
  drawReticleTag(ctx, canvasW, dpr, cx, cy, apR + 10 * dpr, `${zoomTag} · ZOOM ${pct}% · ${relZoom.toFixed(2)}×${dir}`, `rgba(${rgb}, 0.95)`);

  ctx.restore();
}

function drawActReticle(ctx: CanvasRenderingContext2D, canvasW: number, dpr: number, px1: number, rgb: string, palette: ThemePalette, state: AppState): void {
  const { gesture, dragNode, dragMoved, panning } = state;
  const ah = gesture.actHand;
  const cx = Math.round(ah.x * dpr);
  const cy = Math.round(ah.y * dpr);
  const pinched = ah.pinched;
  const isMoving = Boolean((dragNode && dragMoved) || panning);
  const activeRgb = pinched ? palette.accentRgb : rgb;
  const actTag = gesture.zoomSide === "left" ? "R" : "L";

  ctx.save();

  const pinchProg = pinched ? 1 : clamp01((1.15 - ah.pinchRatio) / Math.max(0.2, 1.15 - gesture.pinchDown));
  if (pinched) {
    const dR = (isMoving ? 8.5 : 6.5) * dpr;
    ctx.fillStyle = `rgba(${activeRgb}, 0.24)`;
    ctx.strokeStyle = `rgba(${activeRgb}, 0.98)`;
    ctx.lineWidth = Math.max(1, Math.round(1.6 * dpr));
    ctx.beginPath();
    ctx.moveTo(cx, cy - dR);
    ctx.lineTo(cx + dR, cy);
    ctx.lineTo(cx, cy + dR);
    ctx.lineTo(cx - dR, cy);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    ctx.fillStyle = "#ffffff";
    ctx.beginPath();
    ctx.arc(cx, cy, Math.max(1.5, 2.2 * dpr), 0, Math.PI * 2);
    ctx.fill();

    if (isMoving) {
      const bHalf = Math.round(14 * dpr);
      ctx.strokeStyle = `rgba(${activeRgb}, 0.92)`;
      ctx.lineWidth = Math.max(1, Math.round(1.4 * dpr));
      drawCornerBrackets(ctx, cx - bHalf, cy - bHalf, bHalf * 2, bHalf * 2, Math.round(5 * dpr));
    }
  } else {
    const innerR = (14 - pinchProg * 7) * dpr;
    ctx.strokeStyle = `rgba(${activeRgb}, ${(0.45 + pinchProg * 0.5).toFixed(3)})`;
    ctx.lineWidth = Math.max(1, Math.round((1.1 + pinchProg * 0.6) * dpr));
    for (const base of [0, Math.PI]) {
      ctx.beginPath();
      ctx.arc(cx, cy, innerR, base - 0.75, base + 0.75);
      ctx.stroke();
    }
    drawCrosshair(ctx, cx, cy, Math.round(5 * dpr), px1, `rgba(${activeRgb}, 0.94)`);
  }

  const modeTag = pinched ? (dragNode && dragMoved ? "DRAG" : panning ? "PAN" : "PINCH") : "AIM";
  drawReticleTag(ctx, canvasW, dpr, cx, cy, (isMoving ? 22 : 19) * dpr, `${actTag} · ${modeTag}`, `rgba(${activeRgb}, ${pinched ? "0.96" : "0.86"})`);

  ctx.restore();
}

function drawHandSkeletons(ctx: CanvasRenderingContext2D, dpr: number, px1: number, palette: ThemePalette, gesture: GestureState): void {
  ctx.save();
  for (const hand of gesture.projectedHands) {
    const pts = hand.pts;
    const isZoom = hand.role === "zoom";
    const handRgb = isZoom ? palette.inflowRgb : palette.accentRgb;

    drawSegments(ctx, dpr, pts, HAND_BONES, `rgba(${handRgb}, 0.24)`, px1);
    drawSegments(ctx, dpr, pts, THUMB_INDEX_BONES, `rgba(${handRgb}, 0.65)`, Math.max(1, Math.round(1.5 * dpr)));
    if (!isZoom) {
      drawSegments(ctx, dpr, pts, PINCH_RUNGS, `rgba(${palette.gridRgb}, 0.42)`, px1);
      drawSegments(
        ctx,
        dpr,
        pts,
        [[4, 8]],
        `rgba(${hand.pinched ? palette.tensionRgb : palette.accentRgb}, ${hand.pinched ? "0.94" : "0.62"})`,
        Math.max(1, Math.round((hand.pinched ? 2.2 : 1.25) * dpr)),
      );
    }

    ctx.fillStyle = `rgba(${handRgb}, 0.68)`;
    for (let i = 0; i < pts.length; i++) {
      ctx.beginPath();
      ctx.arc(pts[i].x * dpr, pts[i].y * dpr, (i === 4 || i === 8 ? 2.8 : 1.4) * dpr, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  ctx.restore();
}

function drawSegments(
  ctx: CanvasRenderingContext2D,
  dpr: number,
  pts: readonly Point2D[],
  pairs: readonly (readonly [number, number])[],
  strokeStyle: string,
  lineWidth: number,
): void {
  ctx.strokeStyle = strokeStyle;
  ctx.lineWidth = lineWidth;
  ctx.beginPath();
  for (let i = 0; i < pairs.length; i++) {
    const [a, b] = pairs[i];
    ctx.moveTo(pts[a].x * dpr, pts[a].y * dpr);
    ctx.lineTo(pts[b].x * dpr, pts[b].y * dpr);
  }
  ctx.stroke();
}

function drawCrosshair(ctx: CanvasRenderingContext2D, cx: number, cy: number, arm: number, thickness: number, fillStyle: string): void {
  ctx.fillStyle = fillStyle;
  ctx.fillRect(cx - arm, cy - Math.floor(thickness / 2), arm * 2 + thickness, thickness);
  ctx.fillRect(cx - Math.floor(thickness / 2), cy - arm, thickness, arm * 2 + thickness);
}

function drawReticleTag(
  ctx: CanvasRenderingContext2D,
  canvasW: number,
  dpr: number,
  cx: number,
  cy: number,
  offsetPx: number,
  text: string,
  fillStyle: string,
): void {
  ctx.font = `600 ${Math.round(8.5 * dpr)}px "IBM Plex Mono", monospace`;
  const textW = ctx.measureText(text).width;
  const tx = cx + offsetPx + textW + 8 * dpr > canvasW ? cx - offsetPx - textW : cx + offsetPx;
  ctx.fillStyle = fillStyle;
  ctx.fillText(text, Math.round(tx), Math.round(cy + 3 * dpr));
}

function drawCardBrackets(ctx: CanvasRenderingContext2D, dpr: number, node: ConceptNode, rgb: string, alpha: number): void {
  const g = Math.round(5 * dpr);
  ctx.save();
  ctx.strokeStyle = `rgba(${rgb}, ${clamp01(alpha).toFixed(3)})`;
  ctx.lineWidth = Math.max(1, Math.round(1.25 * dpr));
  drawCornerBrackets(
    ctx,
    Math.round((node.sx - node.curW / 2) * dpr) - g,
    Math.round((node.sy - node.curH / 2) * dpr) - g,
    Math.round(node.curW * dpr) + g * 2,
    Math.round(node.curH * dpr) + g * 2,
    Math.round(8 * dpr),
  );
  ctx.restore();
}

function drawCornerBrackets(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, leg: number): void {
  ctx.beginPath();
  ctx.moveTo(x, y + leg);
  ctx.lineTo(x, y);
  ctx.lineTo(x + leg, y);
  ctx.moveTo(x + w - leg, y);
  ctx.lineTo(x + w, y);
  ctx.lineTo(x + w, y + leg);
  ctx.moveTo(x, y + h - leg);
  ctx.lineTo(x, y + h);
  ctx.lineTo(x + leg, y + h);
  ctx.moveTo(x + w - leg, y + h);
  ctx.lineTo(x + w, y + h);
  ctx.lineTo(x + w, y + h - leg);
  ctx.stroke();
}
