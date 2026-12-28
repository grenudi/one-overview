// =========================================================================
// HELIOS Holistic Codex — Shared Domain, Simulation & Controller Types
// =========================================================================

export type LayoutId = "constellation" | "sunburst" | "grid" | "spectra";
export type ThemeId = "oblivion" | "elite" | "nasapunk";
export type NodeKind = "SYNTHESIS" | "TENSION" | "MECHANISM" | "CONSTRAINT" | "HYPOTHESIS" | "MITIGATION";
export type PointerSource = "mouse" | "gesture";
export type ZoomSource = PointerSource | "preset";
export type HandSide = "left" | "right";

export interface Point2D {
  x: number;
  y: number;
}

export interface BasisDef {
  readonly sym: string;
  readonly code: string;
  readonly name: string;
}

export interface DomainAnchor {
  readonly id: string;
  readonly deck: number;
  readonly label: string;
  readonly short: string;
  readonly x: number;
  readonly y: number;
}

export type ConceptFactor = readonly [name: string, weight: number];

export interface RawConceptNode {
  readonly id: string;
  readonly deck: number;
  readonly short: string;
  readonly title: string;
  readonly kind: NodeKind;
  readonly tension: boolean;
  readonly x: number;
  readonly y: number;
  readonly v: readonly [number, number, number, number, number];
  readonly claim: string;
  readonly factors: readonly ConceptFactor[];
  readonly precedent: string;
}

export interface ConceptNode extends RawConceptNode {
  homeX: number;
  homeY: number;
  customX: number;
  customY: number;
  att: number;
  detail: number;
  surge: number;
  sx: number;
  sy: number;
  curW: number;
  curH: number;
  inited: boolean;
  sigma: number;
  domIdx: number;
  basisEq: string;
  fluidMass?: number;
  isBlooming?: boolean;
  listDepthT?: number;
  dispScore?: number;
  sortVel?: number;
  tx: number;
  ty: number;
}

export type ConceptEdge = readonly [fromId: string, toId: string, verb: string, weight: number, mechNote: string];

export interface GraphData {
  readonly nodes: ConceptNode[];
  readonly edges: readonly ConceptEdge[];
  readonly domains: readonly DomainAnchor[];
  readonly nodeMap: Map<string, ConceptNode>;
  readonly inDeg: Map<string, number>;
  readonly outDeg: Map<string, number>;
  readonly neighbors: Map<string, Set<string>>;
  readonly adjList: Map<string, string[]>;
  readonly edgeCosines: readonly number[];
}

export interface LayoutTarget {
  wx: number;
  wy: number;
  listRow: boolean;
  deck?: number;
  ring?: number;
  col?: number;
  row?: number;
  rank?: number;
  score?: number;
}

export interface SpectraRails {
  leftW: number;
  rightW: number;
  leftRailX: number;
  leftSpineX: number;
  cardLeft: number;
  cardRight: number;
  cardW: number;
  colCenterX: number;
  rightX: number;
  rightEdgeX: number;
  totalW: number;
  budget: number;
  totalH: number;
  centeredTop: number;
  listTop: number;
  listBottom: number;
  headerTop: number;
  vis: number;
}

export interface WorldBounds {
  minX: number;
  maxX: number;
  minY: number;
  maxY: number;
  cx: number;
  cy: number;
  w: number;
  h: number;
}

export interface ThemePalette {
  accentRgb: string;
  tensionRgb: string;
  inflowRgb: string;
  gridRgb: string;
  border: string;
  borderStrong: string;
}

export interface ViewRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface CameraState {
  panX: number;
  panY: number;
  zoom: number;
  baseScale: number;
  targetZoom: number;
  targetPanX: number;
  targetPanY: number;
}

export interface LensState {
  x: number;
  y: number;
  tx: number;
  ty: number;
  strength: number;
  targetStrength: number;
}

export interface SunburstOrbit {
  ring: number;
  angle: number;
}

export interface DragGridSlot {
  col: number;
  row: number;
  idx: number;
}

export interface DragSunburstSnap {
  ring: number;
  angle: number;
  isHub: boolean;
}

export interface ProjectedHand {
  pts: Point2D[];
  role: "zoom" | "act";
  pinched?: boolean;
}

export interface ZoomHandState {
  present: boolean;
  x: number;
  y: number;
  tipThumb: Point2D;
  tipIndex: Point2D;
  committedOpen: number;
  zoomDir: -1 | 0 | 1;
  targetNodeId: string | null;
}

export interface ActHandState {
  present: boolean;
  x: number;
  y: number;
  pinched: boolean;
  pinchRatio: number;
}

export interface GestureState {
  running: boolean;
  zoomSide: HandSide;
  skeletonVisible: boolean;
  maxZoom: number;
  pinchDown: number;
  smoothing: number;
  status: string;
  error: string | null;
  fps: number;
  latencyMs: number;
  handPresent: boolean;
  zoomHand: ZoomHandState;
  actHand: ActHandState;
  projectedHands: ProjectedHand[];
}

export interface AppState {
  layout: LayoutId;
  activeBasis: number;
  sunburstCenterId: string;
  lensRadius: number;
  attSpeed: number;
  tourEnabled: boolean;

  view: ViewRect;
  cam: CameraState;
  lens: LensState;
  zoomPivot: Point2D;
  palette: ThemePalette;

  pointerInside: boolean;
  pointerSource: PointerSource | null;
  activePressSource: PointerSource | null;
  panning: boolean;
  panLast: Point2D;
  spaceHeld: boolean;
  spaceUsedForPan: boolean;

  lockedNodeId: string | null;
  listActiveId: string | null;
  immersionNodeId: string | null;
  hoveredNodeId: string | null;
  zoomFocusId: string | null;
  zoomFocusUntil: number;
  zoomPtr: Point2D;
  fullBlend: number;
  wasImmersed: boolean;

  lastActiveId: string | null;
  activeSinceMs: number;
  edgeFlashed: Uint8Array;

  prevFluidRank: number;
  layoutChangedMs: number;
  basisChangedMs: number;

  dragNode: ConceptNode | null;
  dragStartPtr: Point2D;
  dragOffset: Point2D;
  dragMoved: boolean;
  gridCustomOrder: string[] | null;
  spectraCustomOrder: string[] | null;
  sunburstOrbits: Map<string, SunburstOrbit>;
  dragGridSlot: DragGridSlot | null;
  dragSpectraSlot: number;
  dragSunburstSnap: DragSunburstSnap | null;

  gesture: GestureState;
}

export interface DomRefs {
  viewport: HTMLElement;
  camBg: HTMLVideoElement;
  bgCanvas: HTMLCanvasElement;
  retCanvas: HTMLCanvasElement;
  domainLayer: HTMLDivElement;
  edgesSvg: SVGSVGElement;
  edgeLabelsLayer: HTMLDivElement;
  nodesLayer: HTMLDivElement;

  hudLayoutPill: HTMLSpanElement;
  hudMenuPill: HTMLButtonElement;
  railBackdrop: HTMLDivElement;
  focusLine: HTMLDivElement;
  hudGesturePill: HTMLButtonElement;
  hudGestureTxt: HTMLSpanElement;
  hudPackPill: HTMLButtonElement;
  hudPackTxt: HTMLSpanElement;
  hudAudioPill: HTMLButtonElement;
  hudAudioTxt: HTMLSpanElement;
  hudVuBars: HTMLElement[];

  gestureToggle: HTMLButtonElement;
  gestureIcon: HTMLSpanElement;
  gestureLabel: HTMLSpanElement;
  gestureHint: HTMLSpanElement;
  gestureTelemetry: HTMLDivElement;
  gestureConfig: HTMLDivElement;
  gestureStatus: HTMLSpanElement;
  gestureReadout: HTMLSpanElement;
  gestureSwap: HTMLButtonElement;
  gestureSkeleton: HTMLButtonElement;
  camDimSlider: HTMLInputElement;
  camDimVal: HTMLSpanElement;

  basisGroup: HTMLDivElement;
  basisHint: HTMLSpanElement;
  layoutBtns: HTMLButtonElement[];
  basisBtns: HTMLButtonElement[];
  themeBtns: HTMLButtonElement[];
  zoomSlider: HTMLInputElement;
  zoomVal: HTMLSpanElement;

  soundPackHint: HTMLSpanElement;
  audioConfig: HTMLDivElement;
  packBtns: HTMLButtonElement[];
  audioToggle: HTMLButtonElement;
  audioIcon: HTMLSpanElement;
  audioLabel: HTMLSpanElement;
  sfxTestBtn: HTMLButtonElement;
  volSlider: HTMLInputElement;
  volVal: HTMLSpanElement;

  tourToggle: HTMLButtonElement;
  tourIcon: HTMLSpanElement;
  tourLabel: HTMLSpanElement;
  radSlider: HTMLInputElement;
  radVal: HTMLSpanElement;
  dampSlider: HTMLInputElement;
  dampVal: HTMLSpanElement;

  resetBtn: HTMLButtonElement;
  cleanBtn: HTMLButtonElement;
  restoreRailBtn: HTMLButtonElement;
  fullBtn: HTMLButtonElement;
}

export interface NodeCardDom {
  el: HTMLElement;
  scoreEl: HTMLElement;
  basisCols: HTMLElement[];
  vis?: boolean;
  geo?: string;
  w?: number;
  h?: number;
  op?: string;
  pe?: string;
  z?: string;
  att?: string;
  surge?: string;
  prim?: boolean;
  nbr?: boolean;
  bloom?: boolean;
  full?: boolean;
}

export interface RelPillDom {
  el: HTMLDivElement;
  html?: string;
  cls?: string;
}

export interface SceneRefs {
  domainEls: Map<string, HTMLDivElement>;
  nodeEls: Map<string, NodeCardDom>;
  relPillEls: RelPillDom[];
}

export interface RevealEngine {
  initCard(el: HTMLElement, node: ConceptNode): void;
  resetCard(node: ConceptNode | null | undefined): void;
  syncNode(node: ConceptNode, w: number, h: number, nowMs: number): void;
  step(nowMs: number): void;
}

export interface BeginPressOptions {
  targetEl?: EventTarget | null;
  forcePan?: boolean;
  isTouch?: boolean;
}

export interface InteractionController {
  syncViewRect(): ViewRect;
  panForX(screenX: number): number;
  isPointInNode(node: ConceptNode | undefined, px: number, py: number, pad?: number): boolean;
  findHoveredNodeAt(px: number, py: number): string | null;
  fitWorld(immediate?: boolean): void;
  triggerActivationWave(nodeId: string, nowMs: number, playFocus?: boolean): void;
  setLayout(name: LayoutId, recenter?: boolean, withSfx?: boolean): void;
  setBasis(idx: number): void;
  resetScene(): void;
  jumpToFullNode(targetId: string): void;
  exitFullPanel(): void;
  zoomToMultiplier(mult: number): void;
  movePointer(x: number, y: number, source: PointerSource, explicitHitNodeId?: string | null): void;
  beginPress(x: number, y: number, source: PointerSource, options?: BeginPressOptions): boolean;
  endPress(source: PointerSource): void;
  leavePointer(source: PointerSource): void;
  zoomAt(ax: number, ay: number, factor: number, source: ZoomSource, explicitHitNodeId?: string | null): void;
  zoomToAbsolute(ax: number, ay: number, targetRel: number, source: ZoomSource): void;
  syncActiveDrag(): void;
}

export interface GestureController {
  start(): Promise<void>;
  stop(): void;
  toggle(): Promise<void>;
  swapHands(): void;
  step(nowMs: number): void;
}

export interface ControlsController {
  syncAudioUI(): void;
  syncTourUI(): void;
  syncLayoutButtons(): void;
  syncGestureUI(): void;
  syncZoomUI(relZoom: number): void;
}
