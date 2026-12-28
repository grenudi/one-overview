// =========================================================================
// HELIOS Multi-Pack Studio Audio Adapter (Flight · Monolith · Aether)
// Thin semantic interaction cue layer over the shared StudioSynthCore.
// =========================================================================

import { LYDIAN, StudioSynthCore, type SoundPackId } from "../audio/studio-synth.ts";
import { clamp, clamp01 } from "./layouts.ts";
import type { ConceptNode, ThemeId } from "./types.ts";

export type { SoundPackId };

export interface SoundPackMeta {
  readonly id: SoundPackId;
  readonly label: string;
  readonly short: string;
  readonly hint: string;
}

export const SOUND_PACK_ORDER: readonly SoundPackId[] = ["flight", "monolith", "aether"];

export const SOUND_PACKS: Readonly<Record<SoundPackId, SoundPackMeta>> = {
  flight: { id: "flight", label: "Flight", short: "FLIGHT", hint: "HOTAS · Quartz" },
  monolith: { id: "monolith", label: "Monolith", short: "MONOLITH", hint: "Lab · Velvet Bass" },
  aether: { id: "aether", label: "Aether", short: "AETHER", hint: "Lydian · Silk" },
};

export interface HeliosAudioOptions {
  defaultPack?: SoundPackId;
  onStateChange?: () => void;
}

export class HeliosAudioEngine {
  enabled = true;
  volume = 0.75;
  pack: SoundPackId;
  theme: ThemeId = "oblivion";

  private readonly synth: StudioSynthCore;
  private readonly onStateChange: () => void;
  private vuData: Uint8Array<ArrayBuffer> | null = null;

  private lastFocusMs = 0;
  private lastFocusNodeId: string | null = null;
  private lastSurgeMs = 0;
  private lastSurgeNodeId: string | null = null;
  private lastZoomMs = 0;
  private lastDragMs = 0;
  private lastArrivalMs = 0;
  private arrivalStreak = 0;

  constructor({ defaultPack = "flight", onStateChange = () => {} }: HeliosAudioOptions = {}) {
    this.pack = defaultPack in SOUND_PACKS ? defaultPack : "flight";
    this.onStateChange = onStateChange;
    this.synth = new StudioSynthCore({
      fftSize: 64,
      smoothingTimeConstant: 0.68,
      analyserAfterMaster: false,
      initialGain: this.volume,
      initialSpace: 0.48,
      initialSubBoostDb: 1.5,
      onUnlocked: () => this.onStateChange(),
    });
  }

  get ctx(): AudioContext | null {
    return this.synth.ctx;
  }

  get unlocked(): boolean {
    return this.synth.unlocked;
  }

  ensureReady(fromUserGesture = false): boolean {
    if (!this.enabled) return false;
    const ctx = this.synth.ensureContext(fromUserGesture, !this.enabled);
    if (ctx && !this.vuData && this.synth.analyser) {
      this.vuData = new Uint8Array(this.synth.analyser.frequencyBinCount);
    }
    return ctx !== null;
  }

  setPack(name: SoundPackId, playPreview = true): void {
    if (!(name in SOUND_PACKS)) return;
    this.pack = name;
    if (playPreview && !this.enabled) {
      this.setEnabled(true);
    } else {
      this.onStateChange();
    }
    if (playPreview && this.enabled && this.ensureReady(true)) {
      this.playPackPreview();
    }
  }

  cyclePack(playPreview = true): SoundPackId {
    const idx = SOUND_PACK_ORDER.indexOf(this.pack);
    const next = SOUND_PACK_ORDER[(idx + 1) % SOUND_PACK_ORDER.length];
    this.setPack(next, playPreview);
    return next;
  }

  setTheme(name: ThemeId, playTransfer = true): void {
    const prev = this.theme;
    this.theme = name;
    if (!this.enabled) return;
    if (!this.synth.ctx && playTransfer) this.ensureReady(true);
    if (!this.synth.ctx) return;
    if (playTransfer && prev !== name) this.playThemeTransfer();
  }

  setEnabled(on: boolean): void {
    this.enabled = Boolean(on);
    if (this.enabled) this.ensureReady(true);
    this.synth.setMutedGain(!this.enabled, 0.025);
    this.onStateChange();
  }

  setVolume(v: number): void {
    this.volume = clamp01(v);
    this.synth.setMasterGain(this.volume, 0.02, this.enabled);
  }

  getVuLevels(): [number, number, number, number] {
    if (!this.synth.ctx || !this.synth.analyser || !this.vuData || !this.enabled || this.synth.ctx.state !== "running") {
      return [0.08, 0.08, 0.08, 0.08];
    }
    this.synth.analyser.getByteFrequencyData(this.vuData);
    const d = this.vuData;
    return [
      Math.min(1, (d[1] + d[2]) / 320),
      Math.min(1, (d[4] + d[5] + d[6]) / 380),
      Math.min(1, (d[9] + d[11] + d[13]) / 340),
      Math.min(1, (d[16] + d[20] + d[24]) / 290),
    ];
  }

  // ---- Semantic Interaction Cues ----

  playPackPreview(): void {
    if (!this.ensureReady(true) || !this.synth.ctx) return;
    this.synth.triggerCue(this.pack, "click", { pan: 0, scale: 1.0 });
    if (this.pack === "monolith") {
      const t = this.synth.ctx.currentTime + 0.024;
      this.synth.subImpact(this.synth.getBus("monolith"), { t, dur: 0.24, f0: 102, f1: 36.71, gain: 0.24, pan: 0, wet: 0.26, satHarmonic: 0.28 });
    }
  }

  playFocusLock(node: ConceptNode | null, pan = 0, isAuto = false): void {
    if (!this.ensureReady(!isAuto)) return;
    const nowMs = performance.now();
    const nodeId = node?.id ?? null;
    if (nodeId && nodeId === this.lastFocusNodeId && nowMs - this.lastFocusMs < 45) return;
    this.lastFocusNodeId = nodeId;
    this.lastFocusMs = nowMs;
    this.arrivalStreak = 0;

    this.synth.triggerCue(this.pack, "hover", { pan, scale: isAuto ? 0.48 : 1.0 });
  }

  playElectricSurge(_node: ConceptNode | null, outCount = 1, inCount = 0, pan = 0, isAuto = false): void {
    if (!this.ensureReady(!isAuto) || !this.synth.ctx) return;
    const nowMs = performance.now();
    const nodeId = _node?.id ?? null;
    if (nodeId && nodeId === this.lastSurgeNodeId && nowMs - this.lastSurgeMs < 45) return;
    this.lastSurgeNodeId = nodeId;
    this.lastSurgeMs = nowMs;
    this.arrivalStreak = 0;

    const t = this.synth.ctx.currentTime + 0.003;
    const energy = Math.min(1.15, 0.65 + (outCount + inCount) * 0.08) * (isAuto ? 0.4 : 0.85);
    const outgoing = outCount >= inCount;
    const bus = this.synth.getBus(this.pack);

    if (this.pack === "monolith") {
      this.synth.shapedNoise(bus, {
        t,
        dur: 0.14,
        buf: "pink",
        fType: "bandpass",
        f0: outgoing ? 260 : 520,
        f1: outgoing ? 520 : 240,
        Q: 1.3,
        gain: 0.036 * energy,
        pan,
        wet: 0.22,
        atk: 0.014,
      });
    } else if (this.pack === "aether") {
      this.synth.shapedNoise(bus, {
        t,
        dur: 0.18,
        buf: "pink",
        fType: "bandpass",
        f0: outgoing ? 2400 : 3400,
        f1: outgoing ? 3400 : 2200,
        Q: 2.0,
        gain: 0.015 * energy,
        pan,
        wet: 0.4,
        atk: 0.02,
      });
    } else {
      this.synth.shapedNoise(bus, {
        t,
        dur: 0.11,
        buf: "pink",
        fType: "bandpass",
        f0: outgoing ? 860 : 1240,
        f1: outgoing ? 1240 : 780,
        Q: 1.6,
        gain: 0.032 * energy,
        pan,
        wet: 0.18,
        atk: 0.01,
      });
    }
  }

  playCapacitiveArrival(_node: ConceptNode | null, pan = 0, isAuto = false): void {
    if (!this.ensureReady(!isAuto) || !this.synth.ctx) return;
    const nowMs = performance.now();
    this.arrivalStreak = nowMs - this.lastArrivalMs < 130 ? Math.min(3, this.arrivalStreak + 1) : 0;
    if (this.arrivalStreak > 2) return;
    this.lastArrivalMs = nowMs;

    const t = this.synth.ctx.currentTime + 0.003 + this.arrivalStreak * 0.024;
    const atten = (isAuto ? 0.4 : 0.78) * (1 - this.arrivalStreak * 0.16);
    const bus = this.synth.getBus(this.pack);

    if (this.pack === "monolith") {
      this.synth.dryClick(bus, {
        t,
        freq: 1680,
        Q: 2.1,
        dur: 0.0055,
        gain: 0.036 * atten,
        bodyF0: 96,
        bodyF1: 56,
        bodyDur: 0.016,
        bodyGain: 0.042 * atten,
        pan,
        wet: 0.05,
      });
    } else if (this.pack === "aether") {
      this.synth.slenderTone(bus, {
        t,
        dur: 0.24,
        freq: LYDIAN.A5,
        gain: 0.028 * atten,
        atk: 0.004,
        pan,
        wet: 0.3,
        air: 0.004,
        warmth: 0.1,
      });
    } else {
      this.synth.flightDetent(bus, t, 2900, 152, pan, 0.36 * atten);
    }
  }

  playZoomDetent(dir: -1 | 1, relZoom = 1, layerCrossed = false): void {
    if (!this.ensureReady(true)) return;
    const nowMs = performance.now();
    if (!layerCrossed && nowMs - this.lastZoomMs < 16) return;
    this.lastZoomMs = nowMs;

    const norm = (Math.log(Math.max(0.55, relZoom)) - Math.log(0.65)) / (Math.log(5.5) - Math.log(0.65));
    const step = clamp(Math.round(norm * 9), 0, 9);
    this.synth.zoomStep = step;

    this.synth.triggerCue(this.pack, dir > 0 ? "zoomIn" : "zoomOut", { pan: 0, step, tierHit: layerCrossed });
  }

  playDragPickup(_node: ConceptNode | null, pan = 0): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "drag", { pan, engaged: true });
  }

  playDragMove(speedPx: number, pan = 0): void {
    if (!this.ensureReady(true) || !this.synth.ctx) return;
    const nowMs = performance.now();
    if (nowMs - this.lastDragMs < 62 || speedPx < 6) return;
    this.lastDragMs = nowMs;

    const v = Math.min(1, speedPx / 50);
    const bus = this.synth.getBus(this.pack);
    const f0 = this.pack === "aether" ? 1800 + v * 1600 : this.pack === "monolith" ? 540 + v * 920 : 820 + v * 1500;
    const gain = (this.pack === "aether" ? 0.01 : 0.018) + v * (this.pack === "aether" ? 0.016 : 0.028);
    this.synth.shapedNoise(bus, {
      t: this.synth.ctx.currentTime + 0.002,
      dur: 0.056,
      buf: "pink",
      fType: "bandpass",
      f0,
      Q: 3.2,
      gain,
      pan,
      wet: this.pack === "aether" ? 0.28 : 0.12,
      atk: 0.012,
    });
  }

  playDragDrop(_node: ConceptNode | null, pan = 0): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "drag", { pan, engaged: false });
  }

  playPinToggle(pinned: boolean, _node: ConceptNode | null, pan = 0): void {
    if (!this.ensureReady(true) || !this.synth.ctx) return;
    if (pinned) {
      this.synth.triggerCue(this.pack, "click", { pan });
      return;
    }

    const t = this.synth.ctx.currentTime + 0.003;
    const bus = this.synth.getBus(this.pack);
    if (this.pack === "monolith") {
      this.synth.labPulse(bus, { t, freq: 880.0, dur: 0.03, gain: 0.056, harmonic: 0.2, pan, wet: 0.14 });
      this.synth.labPulse(bus, { t: t + 0.022, freq: 587.33, dur: 0.044, gain: 0.052, harmonic: 0.16, pan, wet: 0.18 });
      this.synth.dryClick(bus, {
        t: t + 0.022,
        freq: 1460,
        Q: 1.9,
        dur: 0.006,
        gain: 0.1,
        bodyF0: 98,
        bodyF1: 48,
        bodyDur: 0.024,
        bodyGain: 0.12,
        pan,
        wet: 0.05,
      });
    } else if (this.pack === "aether") {
      this.synth.triggerCue("aether", "close", { pan, scale: 0.72 });
    } else {
      this.synth.flightHotas(bus, t, pan, 0.72, false);
      this.synth.shapedNoise(bus, {
        t: t + 0.01,
        dur: 0.068,
        buf: "pink",
        fType: "bandpass",
        f0: 1200,
        f1: 520,
        Q: 1.6,
        gain: 0.06,
        pan,
        wet: 0.18,
        atk: 0.008,
      });
    }
  }

  playLayoutMorph(): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "navSwitch", { pan: 0 });
  }

  playSunburstRecenter(_node: ConceptNode | null, pan = 0): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "navForward", { pan });
  }

  playBasisSwitch(idx: number): void {
    if (!this.ensureReady(true)) return;
    const pan = idx < 0 ? 0 : (idx - 2) * 0.22;
    this.synth.triggerCue(this.pack, idx < 0 ? "navBack" : "navForward", { pan });
  }

  playThemeTransfer(): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "navSwitch", { pan: 0, scale: 0.85 });
  }

  playSpacePan(engaged: boolean): void {
    if (!this.ensureReady(true) || !this.synth.ctx) return;
    const t = this.synth.ctx.currentTime + 0.002;
    const bus = this.synth.getBus(this.pack);
    if (this.pack === "monolith") {
      this.synth.dryClick(bus, {
        t,
        freq: engaged ? 2100 : 1550,
        Q: 2.1,
        dur: 0.006,
        gain: engaged ? 0.11 : 0.085,
        bodyF0: engaged ? 114 : 94,
        bodyF1: 50,
        bodyDur: 0.024,
        bodyGain: engaged ? 0.14 : 0.1,
        pan: 0,
        wet: 0.05,
      });
    } else if (this.pack === "aether") {
      this.synth.slenderTone(bus, {
        t,
        dur: 0.24,
        freq: engaged ? LYDIAN.A5 : LYDIAN.E5,
        gain: engaged ? 0.068 : 0.056,
        atk: 0.0025,
        pan: 0,
        wet: 0.26,
        air: 0.008,
        warmth: 0.12,
      });
    } else {
      this.synth.flightHotas(bus, t, 0, engaged ? 0.8 : 0.62, engaged);
    }
  }

  playUiTick(): void {
    if (!this.ensureReady(true) || !this.synth.ctx) return;
    const t = this.synth.ctx.currentTime + 0.002;
    const bus = this.synth.getBus(this.pack);
    if (this.pack === "monolith") {
      this.synth.dryClick(bus, { t, freq: 1960, Q: 2.2, dur: 0.0055, gain: 0.095, bodyF0: 112, bodyF1: 52, bodyDur: 0.02, bodyGain: 0.11, pan: 0, wet: 0.04 });
    } else if (this.pack === "aether") {
      this.synth.slenderTone(bus, { t, dur: 0.18, freq: LYDIAN.E5, gain: 0.058, atk: 0.002, pan: 0, wet: 0.22, air: 0.008, warmth: 0.12 });
    } else {
      this.synth.flightHotas(bus, t, 0, 0.68, false);
    }
  }

  playReset(): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "close", { pan: 0, scale: 0.86 });
  }

  playPanelDock(entering: boolean): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, entering ? "open" : "close", { pan: 0 });
  }

  playSoundCheck(): void {
    if (!this.ensureReady(true)) return;
    this.synth.triggerCue(this.pack, "hero", { pan: 0 });
  }
}
