// =========================================================================
// Shared Procedural Studio Audio Synthesizer (Monolith · Aether · Flight)
// Three studio-mastered Web Audio sound packs with dedicated convolution
// spaces, psychoacoustic sub-harmonic saturation, and zero-pop envelopes.
// =========================================================================

export type SoundPackId = "flight" | "monolith" | "aether";

export type StudioCueId = "hover" | "click" | "open" | "close" | "zoomIn" | "zoomOut" | "navForward" | "navBack" | "navSwitch" | "drag" | "hero";

export interface StudioTriggerOptions {
  pan?: number;
  step?: number | null;
  engaged?: boolean | null;
  scale?: number;
  tierHit?: boolean;
}

export interface StudioBus {
  dryIn: GainNode;
  wetSend: GainNode;
  wetReturn: GainNode;
  subShelf?: BiquadFilterNode;
}

export interface StudioSynthOptions {
  fftSize?: number;
  smoothingTimeConstant?: number;
  analyserAfterMaster?: boolean;
  initialGain?: number;
  initialSpace?: number;
  initialSubBoostDb?: number;
  hoverDebounceMs?: Record<SoundPackId, number> | null;
  onUnlocked?: () => void;
}

export const LYDIAN = {
  D3: 146.83,
  D4: 293.66,
  E4: 329.63,
  Fs4: 369.99,
  A4: 440.0,
  B4: 493.88,
  Cs5: 554.37,
  D5: 587.33,
  E5: 659.25,
  Fs5: 739.99,
  A5: 880.0,
  B5: 987.77,
  D6: 1174.66,
} as const;

export const AETHER_ZOOM_SCALE = [LYDIAN.D4, LYDIAN.E4, LYDIAN.Fs4, LYDIAN.A4, LYDIAN.B4, LYDIAN.D5, LYDIAN.E5, LYDIAN.Fs5, LYDIAN.A5, LYDIAN.D6] as const;

type NoiseBufferKind = "white" | "pink";

interface WindowWithWebkitAudio extends Window {
  webkitAudioContext?: typeof AudioContext;
}

export class StudioSynthCore {
  ctx: AudioContext | null = null;
  analyser: AnalyserNode | null = null;
  masterGain: GainNode | null = null;
  limiter: DynamicsCompressorNode | null = null;
  unlocked = false;

  zoomStep = 2;
  dragEngaged = false;

  private masterGainValue: number;
  private spaceAmount: number;
  private subBoostDb: number;
  private readonly fftSize: number;
  private readonly smoothingTimeConstant: number;
  private readonly analyserAfterMaster: boolean;
  private readonly hoverDebounceMs: Record<SoundPackId, number> | null;
  private readonly onUnlocked: () => void;

  private bufs: Record<NoiseBufferKind, AudioBuffer> | null = null;
  private irs: Record<SoundPackId, AudioBuffer> | null = null;
  private monoBus: StudioBus | null = null;
  private aethBus: StudioBus | null = null;
  private flightBus: StudioBus | null = null;
  private lastHoverMs = 0;

  constructor(options: StudioSynthOptions = {}) {
    this.fftSize = options.fftSize ?? 64;
    this.smoothingTimeConstant = options.smoothingTimeConstant ?? 0.68;
    this.analyserAfterMaster = options.analyserAfterMaster ?? false;
    this.masterGainValue = options.initialGain ?? 0.75;
    this.spaceAmount = options.initialSpace ?? 0.48;
    this.subBoostDb = options.initialSubBoostDb ?? 1.5;
    this.hoverDebounceMs = options.hoverDebounceMs ?? null;
    this.onUnlocked = options.onUnlocked ?? (() => {});
  }

  ensureContext(fromUserGesture = true, muted = false): AudioContext | null {
    if (!this.ctx) {
      if (!fromUserGesture) return null;
      const AC = window.AudioContext ?? (window as WindowWithWebkitAudio).webkitAudioContext;
      if (!AC) return null;
      const ctx = new AC();
      this.ctx = ctx;

      this.bufs = {
        white: makeWhiteNoise(ctx, 2.0),
        pink: makePinkNoise(ctx, 3.0),
      };
      this.irs = {
        monolith: makeDarkStageIR(ctx, 1.6),
        aether: makeSilkChamberIR(ctx, 1.55),
        flight: makeBulkheadIR(ctx, 0.16),
      };

      this.limiter = ctx.createDynamicsCompressor();
      this.limiter.threshold.value = -2.0;
      this.limiter.knee.value = 3.0;
      this.limiter.ratio.value = 18.0;
      this.limiter.attack.value = 0.001;
      this.limiter.release.value = 0.08;

      this.analyser = ctx.createAnalyser();
      this.analyser.fftSize = this.fftSize;
      this.analyser.smoothingTimeConstant = this.smoothingTimeConstant;

      this.masterGain = ctx.createGain();
      this.masterGain.gain.value = muted ? 0 : this.masterGainValue;

      if (this.analyserAfterMaster) {
        this.limiter.connect(this.masterGain);
        this.masterGain.connect(this.analyser);
        this.analyser.connect(ctx.destination);
      } else {
        this.limiter.connect(this.analyser);
        this.analyser.connect(this.masterGain);
        this.masterGain.connect(ctx.destination);
      }

      this.monoBus = this.buildMonolithBus(ctx);
      this.aethBus = this.buildAetherBus(ctx);
      this.flightBus = this.buildFlightBus(ctx);
      this.syncBusControls(true, muted);
    }

    const state = this.ctx.state as string;
    if (state === "suspended" || state === "interrupted") {
      if (fromUserGesture) {
        void this.ctx
          .resume()
          .then(() => {
            this.unlocked = true;
            this.onUnlocked();
          })
          .catch(() => {});
        return this.ctx;
      }
      return null;
    }

    if (this.ctx.state === "running" && !this.unlocked) {
      this.unlocked = true;
      this.onUnlocked();
    }

    return this.ctx.state === "running" ? this.ctx : null;
  }

  getBus(pack: SoundPackId): StudioBus {
    if (pack === "aether" && this.aethBus) return this.aethBus;
    if (pack === "flight" && this.flightBus) return this.flightBus;
    if (this.monoBus) return this.monoBus;
    throw new Error("Audio buses are not initialized");
  }

  setMasterGain(value: number, timeConstant = 0.025, applyNow = true): void {
    this.masterGainValue = clamp01(value);
    if (applyNow && this.ctx && this.masterGain) {
      this.masterGain.gain.setTargetAtTime(this.masterGainValue, this.ctx.currentTime, timeConstant);
    }
  }

  setMutedGain(muted: boolean, timeConstant = 0.025): void {
    if (this.ctx && this.masterGain) {
      this.masterGain.gain.setTargetAtTime(muted ? 0 : this.masterGainValue, this.ctx.currentTime, timeConstant);
    }
  }

  setSpace(value: number): void {
    this.spaceAmount = clamp01(value);
    this.syncBusControls(false, false);
  }

  setSubBoost(db: number): void {
    this.subBoostDb = clamp(db, -6, 9);
    this.syncBusControls(false, false);
  }

  triggerCue(pack: SoundPackId, cueId: StudioCueId, options: StudioTriggerOptions = {}): void {
    if (!this.ctx) return;
    const { pan = 0, step = null, engaged = null, scale = 1.0, tierHit = false } = options;
    if (pack === "monolith") this.triggerMonolith(cueId, pan, step, engaged, scale, tierHit);
    else if (pack === "aether") this.triggerAether(cueId, pan, step, engaged, scale, tierHit);
    else this.triggerFlight(cueId, pan, step, engaged, scale, tierHit);
  }

  // ---- Studio Synthesis Primitives (Zero-Pop, Zero Robot Beeps) ----

  labPulse(
    bus: StudioBus,
    {
      t,
      freq,
      dur = 0.048,
      gain = 0.088,
      harmonic = 0.26,
      pan = 0,
      wet = 0.22,
      atk = 0.0018,
    }: {
      t: number;
      freq: number;
      dur?: number;
      gain?: number;
      harmonic?: number;
      pan?: number;
      wet?: number;
      atk?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const safeGain = Math.max(0.0002, gain);
    const sum = ctx.createGain();

    const fOsc = ctx.createOscillator();
    fOsc.type = "sine";
    fOsc.frequency.setValueAtTime(freq, t);
    const fG = ctx.createGain();
    fG.gain.value = 0.82;
    fOsc.connect(fG);
    fG.connect(sum);

    const hOsc = ctx.createOscillator();
    hOsc.type = "triangle";
    hOsc.frequency.setValueAtTime(Math.min(11500, freq * 2.0), t);
    const hG = ctx.createGain();
    hG.gain.setValueAtTime(0.0001, t);
    hG.gain.linearRampToValueAtTime(Math.max(0.0002, harmonic), t + atk);
    hG.gain.exponentialRampToValueAtTime(0.0001, t + Math.max(0.012, dur * 0.58));
    hOsc.connect(hG);
    hG.connect(sum);

    const bp = ctx.createBiquadFilter();
    bp.type = "bandpass";
    bp.frequency.setValueAtTime(Math.min(6200, freq * 1.45), t);
    bp.Q.value = 1.05;

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(safeGain, t + atk);
    env.gain.setValueAtTime(Math.max(0.0002, safeGain * 0.85), t + Math.min(dur * 0.35, 0.014));
    env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    sum.connect(bp);
    bp.connect(env);
    this.route(bus, env, pan, wet);

    fOsc.start(t);
    hOsc.start(t);
    fOsc.stop(t + dur + 0.015);
    hOsc.stop(t + dur + 0.015);

    this.shapedNoise(bus, { t, dur: 0.003, buf: "white", fType: "highpass", f0: 4200, Q: 1.0, gain: safeGain * 0.42, pan, wet: wet * 0.4, atk: 0.0005 });
  }

  dryClick(
    bus: StudioBus,
    {
      t,
      freq = 1900,
      Q = 2.0,
      dur = 0.007,
      gain = 0.14,
      bodyF0 = 115,
      bodyF1 = 50,
      bodyDur = 0.03,
      bodyGain = 0.2,
      pan = 0,
      wet = 0.05,
    }: {
      t: number;
      freq?: number;
      Q?: number;
      dur?: number;
      gain?: number;
      bodyF0?: number;
      bodyF1?: number;
      bodyDur?: number;
      bodyGain?: number;
      pan?: number;
      wet?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    this.shapedNoise(bus, { t, dur, buf: "white", fType: "bandpass", f0: freq, f1: freq * 0.65, Q, gain, pan, wet, atk: 0.0008 });

    const osc = ctx.createOscillator();
    osc.type = "triangle";
    osc.frequency.setValueAtTime(Math.max(30, bodyF0), t);
    osc.frequency.exponentialRampToValueAtTime(Math.max(28, bodyF1), t + bodyDur * 0.78);

    const lp = ctx.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 340;

    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(Math.max(0.0002, bodyGain), t + 0.0018);
    g.gain.exponentialRampToValueAtTime(0.0001, t + bodyDur);

    osc.connect(lp);
    lp.connect(g);
    this.route(bus, g, pan, wet * 0.6);
    osc.start(t);
    osc.stop(t + bodyDur + 0.012);
  }

  subImpact(
    bus: StudioBus,
    {
      t,
      dur,
      f0,
      f1,
      gain,
      pan = 0,
      wet = 0.34,
      satHarmonic = 0.34,
    }: {
      t: number;
      dur: number;
      f0: number;
      f1: number;
      gain: number;
      pan?: number;
      wet?: number;
      satHarmonic?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const safeGain = Math.max(0.0002, gain);

    const sub = ctx.createOscillator();
    sub.type = "sine";
    sub.frequency.setValueAtTime(Math.max(24, f0), t);
    sub.frequency.exponentialRampToValueAtTime(Math.max(24, f1), t + dur * 0.68);

    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(safeGain, t + 0.003);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    sub.connect(g);
    this.route(bus, g, pan, wet * 0.5);
    sub.start(t);
    sub.stop(t + dur + 0.02);

    if (satHarmonic > 0.01) {
      const body = ctx.createOscillator();
      body.type = "triangle";
      body.frequency.setValueAtTime(Math.max(48, f0 * 1.98), t);
      body.frequency.exponentialRampToValueAtTime(Math.max(46, f1 * 1.98), t + dur * 0.52);

      const lp = ctx.createBiquadFilter();
      lp.type = "lowpass";
      lp.frequency.setValueAtTime(420, t);
      lp.frequency.exponentialRampToValueAtTime(125, t + dur * 0.58);

      const bg = ctx.createGain();
      bg.gain.setValueAtTime(0.0001, t);
      bg.gain.linearRampToValueAtTime(Math.max(0.0002, safeGain * satHarmonic), t + 0.0025);
      bg.gain.exponentialRampToValueAtTime(0.0001, t + dur * 0.6);
      body.connect(lp);
      lp.connect(bg);
      this.route(bus, bg, pan, wet);
      body.start(t);
      body.stop(t + dur * 0.65 + 0.02);
    }
  }

  velvetBwoom(
    bus: StudioBus,
    {
      t,
      dur,
      fRoot,
      fStart = 90,
      fPeak = 520,
      fEnd = 120,
      gain = 0.2,
      pan = 0,
      wet = 0.48,
    }: {
      t: number;
      dur: number;
      fRoot: number;
      fStart?: number;
      fPeak?: number;
      fEnd?: number;
      gain?: number;
      pan?: number;
      wet?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const safeGain = Math.max(0.0002, gain);
    const sum = ctx.createGain();

    const detunes = [-8, 0, 8.5];
    const pans = [-0.36, 0, 0.36];
    const oscs: OscillatorNode[] = [];

    for (let i = 0; i < detunes.length; i++) {
      const osc = ctx.createOscillator();
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(fRoot * 0.99, t);
      osc.frequency.exponentialRampToValueAtTime(fRoot, t + 0.075);
      osc.frequency.exponentialRampToValueAtTime(fRoot * 0.99, t + dur);
      osc.detune.value = detunes[i];

      const vg = ctx.createGain();
      vg.gain.value = 0.28;
      osc.connect(vg);
      if (typeof ctx.createStereoPanner === "function") {
        const vp = ctx.createStereoPanner();
        vp.pan.value = clamp(pan + pans[i] * 0.45, -0.85, 0.85);
        vg.connect(vp);
        vp.connect(sum);
      } else {
        vg.connect(sum);
      }
      oscs.push(osc);
    }

    const subOsc = ctx.createOscillator();
    subOsc.type = "triangle";
    subOsc.frequency.setValueAtTime(fRoot * 0.5, t);
    const subG = ctx.createGain();
    subG.gain.value = 0.48;
    subOsc.connect(subG);
    subG.connect(sum);
    oscs.push(subOsc);

    const lp1 = ctx.createBiquadFilter();
    const lp2 = ctx.createBiquadFilter();
    lp1.type = lp2.type = "lowpass";
    lp1.Q.value = 1.15;
    lp2.Q.value = 0.85;
    for (const f of [lp1, lp2]) {
      f.frequency.setValueAtTime(fStart, t);
      f.frequency.exponentialRampToValueAtTime(fPeak, t + Math.min(0.14, dur * 0.24));
      f.frequency.exponentialRampToValueAtTime(fEnd, t + dur);
    }

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(safeGain, t + 0.042);
    env.gain.setValueAtTime(Math.max(0.0002, safeGain * 0.88), t + dur * 0.24);
    env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    sum.connect(lp1);
    lp1.connect(lp2);
    lp2.connect(env);
    this.route(bus, env, pan, wet);

    for (const o of oscs) {
      o.start(t);
      o.stop(t + dur + 0.04);
    }
  }

  preSuck(
    bus: StudioBus,
    {
      t,
      dur,
      f0,
      f1,
      gain,
      pan = 0,
      wet = 0.22,
    }: {
      t: number;
      dur: number;
      f0: number;
      f1: number;
      gain: number;
      pan?: number;
      wet?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx || !this.bufs) return;
    const src = ctx.createBufferSource();
    src.buffer = this.bufs.pink;
    const offset = Math.random() * Math.max(0.1, src.buffer.duration - dur - 0.1);

    const bp = ctx.createBiquadFilter();
    bp.type = "bandpass";
    bp.Q.value = 1.3;
    bp.frequency.setValueAtTime(f0, t);
    bp.frequency.exponentialRampToValueAtTime(f1, t + dur);

    const peakT = t + Math.max(0.004, dur - 0.003);
    const endT = Math.max(peakT + 0.002, t + dur);
    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.exponentialRampToValueAtTime(Math.max(0.0002, gain), peakT);
    g.gain.linearRampToValueAtTime(0.0001, endT);

    src.connect(bp);
    bp.connect(g);
    this.route(bus, g, pan, wet);
    src.start(t, offset, dur + 0.015);
  }

  shapedNoise(
    bus: StudioBus,
    {
      t,
      dur,
      buf = "white",
      fType = "bandpass",
      f0 = 2400,
      f1 = null,
      Q = 2.4,
      gain = 0.12,
      pan = 0,
      wet = 0.2,
      atk = 0.002,
    }: {
      t: number;
      dur: number;
      buf?: NoiseBufferKind;
      fType?: BiquadFilterType;
      f0?: number;
      f1?: number | null;
      Q?: number;
      gain?: number;
      pan?: number;
      wet?: number;
      atk?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx || !this.bufs) return;
    const src = ctx.createBufferSource();
    src.buffer = this.bufs[buf];
    const offset = Math.random() * Math.max(0.1, src.buffer.duration - dur - 0.1);

    const flt = ctx.createBiquadFilter();
    flt.type = fType;
    flt.Q.value = Q;
    flt.frequency.setValueAtTime(Math.max(40, f0), t);
    if (f1 && f1 !== f0) flt.frequency.exponentialRampToValueAtTime(Math.max(40, f1), t + dur);

    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(Math.max(0.0002, gain), t + atk);
    g.gain.exponentialRampToValueAtTime(0.0001, t + Math.max(atk + 0.004, dur));

    src.connect(flt);
    flt.connect(g);
    this.route(bus, g, pan, wet);
    src.start(t, offset, dur + 0.02);
  }

  slenderTone(
    bus: StudioBus,
    {
      t,
      dur,
      freq,
      gain = 0.11,
      atk = 0.005,
      pan = 0,
      wet = 0.34,
      air = 0.012,
      warmth = 0.18,
      shimmer = false,
    }: {
      t: number;
      dur: number;
      freq: number;
      gain?: number;
      atk?: number;
      pan?: number;
      wet?: number;
      air?: number;
      warmth?: number;
      shimmer?: boolean;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const safeGain = Math.max(0.0002, gain);

    const pair = [
      { f: freq - 0.32, p: clamp(pan - 0.14, -0.88, 0.88) },
      { f: freq + 0.35, p: clamp(pan + 0.14, -0.88, 0.88) },
    ];
    for (const voice of pair) {
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(voice.f, t);
      const g = ctx.createGain();
      g.gain.setValueAtTime(0.0001, t);
      g.gain.linearRampToValueAtTime(Math.max(0.0002, safeGain * 0.56), t + atk);
      g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
      osc.connect(g);
      this.route(bus, g, voice.p, wet);
      osc.start(t);
      osc.stop(t + dur + 0.025);
    }

    const partials = [
      { mult: 2.0, amp: warmth, dScale: 0.5 },
      { mult: 3.003, amp: warmth * 0.28, dScale: 0.28 },
    ];
    for (const part of partials) {
      const hz = freq * part.mult;
      if (hz > 13500 || part.amp < 0.005) continue;
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(hz, t);
      const d = Math.max(0.05, dur * part.dScale);
      const g = ctx.createGain();
      g.gain.setValueAtTime(0.0001, t);
      g.gain.linearRampToValueAtTime(Math.max(0.0002, safeGain * part.amp), t + Math.max(0.002, atk * 0.7));
      g.gain.exponentialRampToValueAtTime(0.0001, t + d);
      osc.connect(g);
      this.route(bus, g, pan, wet * 0.85);
      osc.start(t);
      osc.stop(t + d + 0.02);
    }

    if (shimmer && freq * 2 < 9500) {
      const ts = t + 0.075;
      const shDur = dur * 0.72;
      const sh = ctx.createOscillator();
      sh.type = "sine";
      sh.frequency.setValueAtTime(freq * 2.0, ts);
      const sg = ctx.createGain();
      sg.gain.setValueAtTime(0.0001, ts);
      sg.gain.linearRampToValueAtTime(Math.max(0.0002, safeGain * 0.11), ts + 0.12);
      sg.gain.exponentialRampToValueAtTime(0.0001, ts + shDur);
      sh.connect(sg);
      this.route(bus, sg, clamp(-pan * 0.4, -0.85, 0.85), 0.75, 0.0);
      sh.start(ts);
      sh.stop(ts + shDur + 0.025);
    }

    if (air > 0.002) {
      this.shapedNoise(bus, {
        t,
        dur: 0.018,
        buf: "pink",
        fType: "bandpass",
        f0: Math.min(6800, freq * 3.4),
        f1: Math.min(7600, freq * 3.9),
        Q: 2.2,
        gain: air,
        pan,
        wet: wet * 0.45,
        atk: 0.0018,
      });
    }
  }

  flightHotas(bus: StudioBus, t: number, pan = 0, scale = 1.0, heavy = false): void {
    this.shapedNoise(bus, { t, dur: 0.006, buf: "white", fType: "bandpass", f0: 3600, Q: 3.4, gain: 0.11 * scale, pan, wet: 0.12, atk: 0.001 });
    this.shapedNoise(bus, { t: t + 0.006, dur: 0.009, buf: "white", fType: "bandpass", f0: 4800, Q: 2.8, gain: 0.21 * scale, pan, wet: 0.18, atk: 0.001 });
    this.flightAlloy(bus, { t: t + 0.0065, dur: heavy ? 0.045 : 0.024, f0: 940, ratios: [1.0, 2.75, 4.62], gain: 0.055 * scale, pan, wet: 0.2 });
    this.subImpact(bus, {
      t: t + 0.01,
      dur: heavy ? 0.068 : 0.036,
      f0: heavy ? 148 : 185,
      f1: heavy ? 42 : 66,
      gain: (heavy ? 0.2 : 0.12) * scale,
      pan,
      wet: 0.1,
      satHarmonic: 0.5,
    });
  }

  flightDetent(bus: StudioBus, t: number, notchHz = 2850, shaftHz = 160, pan = 0, scale = 1.0): void {
    this.shapedNoise(bus, { t, dur: 0.007, buf: "white", fType: "bandpass", f0: notchHz, Q: 4.8, gain: 0.115 * scale, pan, wet: 0.12, atk: 0.001 });
    this.subImpact(bus, { t, dur: 0.022, f0: shaftHz, f1: Math.max(48, shaftHz * 0.42), gain: 0.08 * scale, pan, wet: 0.08, satHarmonic: 0.45 });
  }

  avionicsTone(
    bus: StudioBus,
    {
      t,
      freq,
      dur = 0.08,
      gain = 0.042,
      pan = 0,
      wet = 0.26,
    }: {
      t: number;
      freq: number;
      dur?: number;
      gain?: number;
      pan?: number;
      wet?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const safeGain = Math.max(0.0002, gain);

    const osc = ctx.createOscillator();
    osc.type = "sine";
    osc.frequency.setValueAtTime(freq, t);

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(safeGain, t + 0.004);
    env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    osc.connect(env);
    if (freq * 2 < 11000) {
      const ov = ctx.createOscillator();
      ov.type = "sine";
      ov.frequency.setValueAtTime(freq * 2, t);
      const og = ctx.createGain();
      og.gain.setValueAtTime(0.0001, t);
      og.gain.linearRampToValueAtTime(Math.max(0.0002, safeGain * 0.22), t + 0.003);
      og.gain.exponentialRampToValueAtTime(0.0001, t + Math.max(0.02, dur * 0.55));
      ov.connect(og);
      this.route(bus, og, pan, wet * 0.85);
      ov.start(t);
      ov.stop(t + Math.max(0.025, dur * 0.6));
    }

    this.route(bus, env, pan, wet);
    osc.start(t);
    osc.stop(t + dur + 0.015);
  }

  flightAlloy(
    bus: StudioBus,
    {
      t,
      dur = 0.055,
      f0 = 780,
      ratios = [1.0, 2.756, 4.19, 6.31],
      gain = 0.095,
      pan = 0,
      wet = 0.28,
    }: {
      t: number;
      dur?: number;
      f0?: number;
      ratios?: number[];
      gain?: number;
      pan?: number;
      wet?: number;
    },
  ): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const safeGain = Math.max(0.0002, gain);
    this.shapedNoise(bus, {
      t,
      dur: 0.0055,
      buf: "white",
      fType: "bandpass",
      f0: Math.min(9500, f0 * 4.4),
      Q: 3.4,
      gain: safeGain * 1.5,
      pan,
      wet: wet * 0.7,
      atk: 0.001,
    });
    ratios.forEach((r, idx) => {
      const hz = f0 * r;
      if (hz > 11500) return;
      const d = dur / (1 + idx * 0.78);
      const osc = ctx.createOscillator();
      osc.type = idx === 0 ? "triangle" : "sine";
      osc.frequency.setValueAtTime(hz, t);
      osc.frequency.exponentialRampToValueAtTime(hz * 0.985, t + d);
      const g = ctx.createGain();
      g.gain.setValueAtTime(0.0001, t);
      g.gain.linearRampToValueAtTime(Math.max(0.0002, safeGain * Math.pow(0.54, idx)), t + 0.0012);
      g.gain.exponentialRampToValueAtTime(0.0001, t + Math.max(0.008, d));
      osc.connect(g);
      this.route(bus, g, pan, wet);
      osc.start(t);
      osc.stop(t + d + 0.012);
    });
  }

  // ---- Mastering Bus Builders ----

  private buildMonolithBus(ctx: AudioContext): StudioBus {
    const dryIn = ctx.createGain();
    const wetSend = ctx.createGain();
    const convolver = ctx.createConvolver();
    convolver.buffer = this.irs!.monolith;

    const wetFilter = ctx.createBiquadFilter();
    wetFilter.type = "lowpass";
    wetFilter.frequency.value = 1800;

    const wetReturn = ctx.createGain();
    wetReturn.gain.value = 0.27;

    const subShelf = ctx.createBiquadFilter();
    subShelf.type = "lowshelf";
    subShelf.frequency.value = 68;
    subShelf.gain.value = 2.2 + this.subBoostDb;

    const mudCut = ctx.createBiquadFilter();
    mudCut.type = "peaking";
    mudCut.frequency.value = 320;
    mudCut.Q.value = 1.1;
    mudCut.gain.value = -2.4;

    const warmSat = ctx.createWaveShaper();
    warmSat.curve = makeAnalogDriveCurve(1.25, 0.03);
    warmSat.oversample = "2x";

    const glue = ctx.createDynamicsCompressor();
    glue.threshold.value = -12;
    glue.knee.value = 10;
    glue.ratio.value = 3.5;
    glue.attack.value = 0.005;
    glue.release.value = 0.1;

    dryIn.connect(subShelf);
    wetSend.connect(convolver);
    convolver.connect(wetFilter);
    wetFilter.connect(wetReturn);
    wetReturn.connect(subShelf);

    subShelf.connect(mudCut);
    mudCut.connect(warmSat);
    warmSat.connect(glue);
    glue.connect(this.limiter!);

    return { dryIn, wetSend, wetReturn, subShelf };
  }

  private buildAetherBus(ctx: AudioContext): StudioBus {
    const dryIn = ctx.createGain();
    const wetSend = ctx.createGain();
    const convolver = ctx.createConvolver();
    convolver.buffer = this.irs!.aether;

    const wetHP = ctx.createBiquadFilter();
    wetHP.type = "highpass";
    wetHP.frequency.value = 220;
    const wetLP = ctx.createBiquadFilter();
    wetLP.type = "lowpass";
    wetLP.frequency.value = 5400;

    const wetReturn = ctx.createGain();
    wetReturn.gain.value = 0.21;

    wetSend.connect(convolver);
    convolver.connect(wetHP);
    wetHP.connect(wetLP);
    wetLP.connect(wetReturn);

    const cleanHP = ctx.createBiquadFilter();
    cleanHP.type = "highpass";
    cleanHP.frequency.value = 45;

    const airShelf = ctx.createBiquadFilter();
    airShelf.type = "highshelf";
    airShelf.frequency.value = 7200;
    airShelf.gain.value = 1.8;

    const warmSat = ctx.createWaveShaper();
    warmSat.curve = makeAnalogDriveCurve(1.06, 0.01);
    warmSat.oversample = "2x";

    dryIn.connect(cleanHP);
    wetReturn.connect(cleanHP);
    cleanHP.connect(airShelf);
    airShelf.connect(warmSat);
    warmSat.connect(this.limiter!);

    return { dryIn, wetSend, wetReturn };
  }

  private buildFlightBus(ctx: AudioContext): StudioBus {
    const dryIn = ctx.createGain();
    const wetSend = ctx.createGain();
    const convolver = ctx.createConvolver();
    convolver.buffer = this.irs!.flight;

    const wetFilter = ctx.createBiquadFilter();
    wetFilter.type = "lowpass";
    wetFilter.frequency.value = 5200;

    const wetReturn = ctx.createGain();
    wetReturn.gain.value = 0.22;

    const subShelf = ctx.createBiquadFilter();
    subShelf.type = "lowshelf";
    subShelf.frequency.value = 82;
    subShelf.gain.value = 2.8 + this.subBoostDb;

    const metalPeak = ctx.createBiquadFilter();
    metalPeak.type = "peaking";
    metalPeak.frequency.value = 3150;
    metalPeak.Q.value = 1.25;
    metalPeak.gain.value = 2.2;

    const drive = ctx.createWaveShaper();
    drive.curve = makeAnalogDriveCurve(1.55, 0.08);
    drive.oversample = "2x";

    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -13;
    comp.knee.value = 10;
    comp.ratio.value = 4.5;
    comp.attack.value = 0.002;
    comp.release.value = 0.085;

    dryIn.connect(subShelf);
    wetSend.connect(convolver);
    convolver.connect(wetFilter);
    wetFilter.connect(wetReturn);
    wetReturn.connect(subShelf);

    subShelf.connect(metalPeak);
    metalPeak.connect(drive);
    drive.connect(comp);
    comp.connect(this.limiter!);

    return { dryIn, wetSend, wetReturn, subShelf };
  }

  private syncBusControls(immediate: boolean, muted: boolean): void {
    if (!this.ctx || !this.masterGain || !this.monoBus || !this.aethBus || !this.flightBus) return;
    const now = this.ctx.currentTime;
    const tc = immediate ? 0.005 : 0.03;
    this.masterGain.gain.setTargetAtTime(muted ? 0 : this.masterGainValue, now, tc);
    this.monoBus.wetReturn.gain.setTargetAtTime(0.04 + this.spaceAmount * 0.48, now, tc);
    this.monoBus.subShelf?.gain.setTargetAtTime(2.2 + this.subBoostDb, now, tc);
    this.aethBus.wetReturn.gain.setTargetAtTime(0.04 + this.spaceAmount * 0.36, now, tc);
    this.flightBus.wetReturn.gain.setTargetAtTime(0.04 + this.spaceAmount * 0.38, now, tc);
    this.flightBus.subShelf?.gain.setTargetAtTime(2.8 + this.subBoostDb, now, tc);
  }

  private route(bus: StudioBus, node: AudioNode, pan = 0, wet = 0.25, dry = 1.0): AudioNode {
    const ctx = this.ctx!;
    let out = node;
    if (typeof ctx.createStereoPanner === "function") {
      const p = ctx.createStereoPanner();
      p.pan.value = clamp(pan, -0.88, 0.88);
      node.connect(p);
      out = p;
    }
    if (dry > 0.005) {
      if (dry >= 0.995) {
        out.connect(bus.dryIn);
      } else {
        const dg = ctx.createGain();
        dg.gain.value = dry;
        out.connect(dg);
        dg.connect(bus.dryIn);
      }
    }
    if (wet > 0.005) {
      const wg = ctx.createGain();
      wg.gain.value = wet;
      out.connect(wg);
      wg.connect(bus.wetSend);
    }
    return out;
  }

  private checkHoverDebounce(pack: SoundPackId): boolean {
    if (!this.hoverDebounceMs) return true;
    const nowMs = performance.now();
    if (nowMs - this.lastHoverMs < this.hoverDebounceMs[pack]) return false;
    this.lastHoverMs = nowMs;
    return true;
  }

  // ---- Pack 1: MONOLITH ----

  private triggerMonolith(cueId: StudioCueId, pan: number, step: number | null, engaged: boolean | null, scale: number, tierHit: boolean): void {
    const t = this.ctx!.currentTime + 0.003;
    const bus = this.monoBus!;
    const s = scale;

    switch (cueId) {
      case "hover":
        if (!this.checkHoverDebounce("monolith")) return;
        this.dryClick(bus, { t, freq: 1550, Q: 2.0, dur: 0.006, gain: 0.055 * s, bodyF0: 94, bodyF1: 58, bodyDur: 0.016, bodyGain: 0.05 * s, pan, wet: 0.03 });
        break;

      case "click":
        this.dryClick(bus, { t, freq: 2150, Q: 1.9, dur: 0.0065, gain: 0.16 * s, bodyF0: 122, bodyF1: 48, bodyDur: 0.032, bodyGain: 0.22 * s, pan, wet: 0.05 });
        this.labPulse(bus, { t: t + 0.002, freq: 587.33, dur: 0.036, gain: 0.085 * s, harmonic: 0.24, pan, wet: 0.14 });
        this.labPulse(bus, { t: t + 0.02, freq: 880.0, dur: 0.068, gain: 0.095 * s, harmonic: 0.28, pan, wet: 0.2 });
        break;

      case "open": {
        this.labPulse(bus, { t, freq: 880.0, dur: 0.038, gain: 0.085 * s, harmonic: 0.26, pan: -0.18, wet: 0.26 });
        this.labPulse(bus, { t: t + 0.034, freq: 1174.66, dur: 0.052, gain: 0.095 * s, harmonic: 0.3, pan: 0.18, wet: 0.32 });
        this.preSuck(bus, { t: t + 0.015, dur: 0.055, f0: 115, f1: 580, gain: 0.075 * s, pan: 0, wet: 0.22 });
        const hit = t + 0.072;
        this.subImpact(bus, { t: hit, dur: 0.44, f0: 108, f1: 36.71, gain: 0.44 * s, pan: 0, wet: 0.34, satHarmonic: 0.34 });
        this.velvetBwoom(bus, { t: hit + 0.006, dur: 0.98, fRoot: 73.42, fStart: 95, fPeak: 520, fEnd: 120, gain: 0.19 * s, pan, wet: 0.48 });
        this.labPulse(bus, { t: hit + 0.004, freq: 587.33, dur: 0.24, gain: 0.055 * s, harmonic: 0.18, pan: 0, wet: 0.42, atk: 0.008 });
        break;
      }

      case "close": {
        this.labPulse(bus, { t, freq: 880.0, dur: 0.034, gain: 0.08 * s, harmonic: 0.22, pan: clamp(pan + 0.12, -0.85, 0.85), wet: 0.18 });
        this.labPulse(bus, { t: t + 0.026, freq: 587.33, dur: 0.048, gain: 0.075 * s, harmonic: 0.18, pan: clamp(pan - 0.12, -0.85, 0.85), wet: 0.22 });
        const lock = t + 0.046;
        this.subImpact(bus, { t: lock, dur: 0.28, f0: 104, f1: 34, gain: 0.42 * s, pan, wet: 0.32, satHarmonic: 0.32 });
        this.dryClick(bus, {
          t: lock,
          freq: 1280,
          Q: 1.8,
          dur: 0.008,
          gain: 0.14 * s,
          bodyF0: 110,
          bodyF1: 46,
          bodyDur: 0.03,
          bodyGain: 0.14 * s,
          pan,
          wet: 0.08,
        });
        break;
      }

      case "zoomIn": {
        const idx = step !== null ? step : (this.zoomStep = clamp(this.zoomStep + 1, 0, 9));
        const pitch = Math.pow(1.04, idx - 3);
        const boost = tierHit ? 1.22 : 1.0;
        this.dryClick(bus, {
          t,
          freq: 1950 * pitch,
          Q: 2.6,
          dur: 0.0055,
          gain: 0.11 * s * boost,
          bodyF0: 125 * pitch,
          bodyF1: 58,
          bodyDur: tierHit ? 0.028 : 0.022,
          bodyGain: 0.13 * s * boost,
          pan,
          wet: 0.04,
        });
        break;
      }

      case "zoomOut": {
        const idx = step !== null ? step : (this.zoomStep = clamp(this.zoomStep - 1, 0, 9));
        const pitch = Math.pow(1.04, idx - 3);
        const boost = tierHit ? 1.2 : 1.0;
        this.dryClick(bus, {
          t,
          freq: 1420 * pitch,
          Q: 2.2,
          dur: 0.007,
          gain: 0.095 * s * boost,
          bodyF0: 102 * pitch,
          bodyF1: 46,
          bodyDur: tierHit ? 0.03 : 0.026,
          bodyGain: 0.12 * s * boost,
          pan,
          wet: 0.05,
        });
        break;
      }

      case "navForward": {
        const p0 = clamp(pan - 0.28, -0.85, 0.85);
        const p1 = clamp(pan + 0.28, -0.85, 0.85);
        this.shapedNoise(bus, { t, dur: 0.038, buf: "pink", fType: "bandpass", f0: 620, f1: 1450, Q: 1.6, gain: 0.06 * s, pan: p0, wet: 0.08, atk: 0.004 });
        this.labPulse(bus, { t, freq: 698.46, dur: 0.036, gain: 0.075 * s, harmonic: 0.22, pan: p0, wet: 0.16 });
        this.labPulse(bus, { t: t + 0.034, freq: 880.0, dur: 0.064, gain: 0.092 * s, harmonic: 0.28, pan: p1, wet: 0.22 });
        this.dryClick(bus, {
          t: t + 0.034,
          freq: 1850,
          Q: 1.9,
          dur: 0.006,
          gain: 0.12 * s,
          bodyF0: 108,
          bodyF1: 48,
          bodyDur: 0.03,
          bodyGain: 0.16 * s,
          pan: p1,
          wet: 0.08,
        });
        break;
      }

      case "navBack": {
        const p0 = clamp(pan + 0.28, -0.85, 0.85);
        const p1 = clamp(pan - 0.28, -0.85, 0.85);
        this.shapedNoise(bus, { t, dur: 0.038, buf: "pink", fType: "bandpass", f0: 1150, f1: 460, Q: 1.6, gain: 0.055 * s, pan: p0, wet: 0.08, atk: 0.004 });
        this.labPulse(bus, { t, freq: 880.0, dur: 0.034, gain: 0.072 * s, harmonic: 0.2, pan: p0, wet: 0.16 });
        this.labPulse(bus, { t: t + 0.034, freq: 698.46, dur: 0.062, gain: 0.084 * s, harmonic: 0.22, pan: p1, wet: 0.22 });
        this.dryClick(bus, {
          t: t + 0.034,
          freq: 1380,
          Q: 1.9,
          dur: 0.007,
          gain: 0.11 * s,
          bodyF0: 92,
          bodyF1: 44,
          bodyDur: 0.032,
          bodyGain: 0.15 * s,
          pan: p1,
          wet: 0.08,
        });
        break;
      }

      case "navSwitch": {
        const notes: ReadonlyArray<readonly [number, number, number]> = [
          [587.33, -0.32, 0.0],
          [880.0, 0.0, 0.028],
          [1174.66, 0.32, 0.056],
        ];
        for (const [hz, p, off] of notes) {
          this.dryClick(bus, {
            t: t + off,
            freq: 1950,
            Q: 2.3,
            dur: 0.005,
            gain: 0.085 * s,
            bodyF0: 120,
            bodyF1: 64,
            bodyDur: 0.016,
            bodyGain: 0.09 * s,
            pan: p,
            wet: 0.06,
          });
          this.labPulse(bus, { t: t + off, freq: hz, dur: 0.038, gain: 0.082 * s, harmonic: 0.3, pan: p, wet: 0.24 });
        }
        const land = t + 0.092;
        this.subImpact(bus, { t: land, dur: 0.34, f0: 100, f1: 36.71, gain: 0.4 * s, pan: 0, wet: 0.34, satHarmonic: 0.3 });
        this.velvetBwoom(bus, { t: land + 0.006, dur: 0.54, fRoot: 73.42, fStart: 90, fPeak: 330, fEnd: 110, gain: 0.13 * s, pan, wet: 0.38 });
        break;
      }

      case "drag": {
        const pickup = engaged !== null ? engaged : (this.dragEngaged = !this.dragEngaged);
        if (pickup) {
          this.dryClick(bus, {
            t,
            freq: 2250,
            Q: 2.2,
            dur: 0.006,
            gain: 0.14 * s,
            bodyF0: 96,
            bodyF1: 136,
            bodyDur: 0.024,
            bodyGain: 0.14 * s,
            pan,
            wet: 0.06,
          });
          this.labPulse(bus, { t: t + 0.003, freq: 440.0, dur: 0.032, gain: 0.075 * s, harmonic: 0.25, pan, wet: 0.16 });
          this.labPulse(bus, { t: t + 0.022, freq: 659.25, dur: 0.056, gain: 0.088 * s, harmonic: 0.28, pan, wet: 0.22 });
        } else {
          this.labPulse(bus, { t, freq: 587.33, dur: 0.034, gain: 0.072 * s, harmonic: 0.2, pan, wet: 0.18 });
          this.subImpact(bus, { t: t + 0.008, dur: 0.24, f0: 118, f1: 35, gain: 0.4 * s, pan, wet: 0.26, satHarmonic: 0.3 });
          this.dryClick(bus, {
            t: t + 0.008,
            freq: 1380,
            Q: 1.7,
            dur: 0.008,
            gain: 0.14 * s,
            bodyF0: 124,
            bodyF1: 52,
            bodyDur: 0.028,
            bodyGain: 0.16 * s,
            pan,
            wet: 0.08,
          });
        }
        break;
      }

      case "hero": {
        this.preSuck(bus, { t, dur: 0.12, f0: 85, f1: 720, gain: 0.11 * s, pan: 0, wet: 0.28 });
        this.labPulse(bus, { t: t + 0.008, freq: 587.33, dur: 0.036, gain: 0.075 * s, harmonic: 0.26, pan: -0.35, wet: 0.24 });
        this.labPulse(bus, { t: t + 0.048, freq: 880.0, dur: 0.038, gain: 0.082 * s, harmonic: 0.28, pan: 0, wet: 0.28 });
        this.labPulse(bus, { t: t + 0.088, freq: 1174.66, dur: 0.048, gain: 0.092 * s, harmonic: 0.32, pan: 0.35, wet: 0.34 });
        const impact = t + 0.128;
        this.subImpact(bus, { t: impact, dur: 0.68, f0: 114, f1: 36.71, gain: 0.48 * s, pan: 0, wet: 0.42, satHarmonic: 0.38 });
        this.velvetBwoom(bus, { t: impact + 0.01, dur: 1.45, fRoot: 73.42, fStart: 85, fPeak: 720, fEnd: 135, gain: 0.23 * s, pan: 0, wet: 0.56 });
        const lock = impact + 0.26;
        this.dryClick(bus, {
          t: lock,
          freq: 1920,
          Q: 2.0,
          dur: 0.007,
          gain: 0.14 * s,
          bodyF0: 116,
          bodyF1: 46,
          bodyDur: 0.034,
          bodyGain: 0.18 * s,
          pan: 0,
          wet: 0.14,
        });
        this.labPulse(bus, { t: lock + 0.004, freq: 880.0, dur: 0.042, gain: 0.082 * s, harmonic: 0.28, pan: -0.14, wet: 0.28 });
        this.labPulse(bus, { t: lock + 0.034, freq: 1174.66, dur: 0.14, gain: 0.09 * s, harmonic: 0.24, pan: 0.14, wet: 0.38 });
        break;
      }
    }
  }

  // ---- Pack 2: AETHER ----

  private triggerAether(cueId: StudioCueId, pan: number, step: number | null, engaged: boolean | null, scale: number, tierHit: boolean): void {
    const t = this.ctx!.currentTime + 0.003;
    const bus = this.aethBus!;
    const s = scale;

    switch (cueId) {
      case "hover":
        if (!this.checkHoverDebounce("aether")) return;
        this.slenderTone(bus, { t, dur: 0.26, freq: LYDIAN.D6, gain: 0.048 * s, atk: 0.005, pan, wet: 0.24, air: 0.008 * s, warmth: 0.1 });
        break;

      case "click":
        this.slenderTone(bus, {
          t,
          dur: 0.38,
          freq: LYDIAN.A4,
          gain: 0.115 * s,
          atk: 0.0025,
          pan: clamp(pan - 0.1, -0.85, 0.85),
          wet: 0.24,
          air: 0.014 * s,
          warmth: 0.2,
        });
        this.slenderTone(bus, {
          t: t + 0.036,
          dur: 0.46,
          freq: LYDIAN.E5,
          gain: 0.098 * s,
          atk: 0.003,
          pan: clamp(pan + 0.12, -0.85, 0.85),
          wet: 0.3,
          air: 0.012 * s,
          warmth: 0.16,
        });
        break;

      case "open":
        this.slenderTone(bus, { t: t + 0.02, dur: 1.25, freq: LYDIAN.D3, gain: 0.038 * s, atk: 0.06, pan: 0, wet: 0.32, air: 0, warmth: 0.06 });
        this.slenderTone(bus, {
          t,
          dur: 1.05,
          freq: LYDIAN.D4,
          gain: 0.13 * s,
          atk: 0.008,
          pan: -0.18,
          wet: 0.44,
          air: 0.012 * s,
          warmth: 0.26,
          shimmer: true,
        });
        this.slenderTone(bus, {
          t: t + 0.072,
          dur: 1.18,
          freq: LYDIAN.A4,
          gain: 0.12 * s,
          atk: 0.01,
          pan: 0.2,
          wet: 0.5,
          air: 0.014 * s,
          warmth: 0.2,
          shimmer: true,
        });
        this.slenderTone(bus, { t: t + 0.135, dur: 0.95, freq: LYDIAN.Fs5, gain: 0.042 * s, atk: 0.038, pan: 0.04, wet: 0.55, air: 0.004 * s, warmth: 0.06 });
        break;

      case "close":
        this.slenderTone(bus, {
          t,
          dur: 0.48,
          freq: LYDIAN.E5,
          gain: 0.098 * s,
          atk: 0.004,
          pan: clamp(pan + 0.14, -0.85, 0.85),
          wet: 0.32,
          air: 0.01 * s,
          warmth: 0.15,
        });
        this.slenderTone(bus, {
          t: t + 0.048,
          dur: 0.68,
          freq: LYDIAN.A4,
          gain: 0.108 * s,
          atk: 0.007,
          pan: clamp(pan - 0.14, -0.85, 0.85),
          wet: 0.38,
          air: 0.008 * s,
          warmth: 0.2,
        });
        break;

      case "zoomIn": {
        const idx = step !== null ? clamp(step, 0, AETHER_ZOOM_SCALE.length - 1) : (this.zoomStep = clamp(this.zoomStep + 1, 0, AETHER_ZOOM_SCALE.length - 1));
        this.slenderTone(bus, { t, dur: 0.34, freq: AETHER_ZOOM_SCALE[idx], gain: 0.095 * s, atk: 0.0025, pan, wet: 0.28, air: 0.012 * s, warmth: 0.14 });
        if ((tierHit || idx % 3 === 0) && idx + 2 < AETHER_ZOOM_SCALE.length) {
          this.slenderTone(bus, {
            t: t + 0.032,
            dur: 0.48,
            freq: AETHER_ZOOM_SCALE[idx + 2],
            gain: 0.062 * s,
            atk: 0.004,
            pan: clamp(pan + 0.18, -0.85, 0.85),
            wet: 0.38,
            air: 0.006 * s,
            warmth: 0.1,
          });
        }
        break;
      }

      case "zoomOut": {
        const idx = step !== null ? clamp(step, 0, AETHER_ZOOM_SCALE.length - 1) : (this.zoomStep = clamp(this.zoomStep - 1, 0, AETHER_ZOOM_SCALE.length - 1));
        this.slenderTone(bus, { t, dur: 0.38, freq: AETHER_ZOOM_SCALE[idx], gain: 0.088 * s, atk: 0.003, pan, wet: 0.3, air: 0.01 * s, warmth: 0.16 });
        break;
      }

      case "navForward":
        this.slenderTone(bus, {
          t,
          dur: 0.42,
          freq: LYDIAN.D5,
          gain: 0.102 * s,
          atk: 0.003,
          pan: clamp(pan - 0.28, -0.85, 0.85),
          wet: 0.3,
          air: 0.012 * s,
          warmth: 0.16,
        });
        this.slenderTone(bus, {
          t: t + 0.042,
          dur: 0.54,
          freq: LYDIAN.Fs5,
          gain: 0.096 * s,
          atk: 0.004,
          pan: clamp(pan + 0.28, -0.85, 0.85),
          wet: 0.38,
          air: 0.01 * s,
          warmth: 0.13,
        });
        break;

      case "navBack":
        this.slenderTone(bus, {
          t,
          dur: 0.4,
          freq: LYDIAN.Fs5,
          gain: 0.092 * s,
          atk: 0.003,
          pan: clamp(pan + 0.28, -0.85, 0.85),
          wet: 0.3,
          air: 0.01 * s,
          warmth: 0.13,
        });
        this.slenderTone(bus, {
          t: t + 0.044,
          dur: 0.56,
          freq: LYDIAN.D5,
          gain: 0.1 * s,
          atk: 0.005,
          pan: clamp(pan - 0.28, -0.85, 0.85),
          wet: 0.36,
          air: 0.01 * s,
          warmth: 0.18,
        });
        break;

      case "navSwitch":
        this.slenderTone(bus, {
          t,
          dur: 0.72,
          freq: LYDIAN.A4,
          gain: 0.112 * s,
          atk: 0.005,
          pan: -0.26,
          wet: 0.4,
          air: 0.012 * s,
          warmth: 0.22,
          shimmer: true,
        });
        this.slenderTone(bus, {
          t: t + 0.068,
          dur: 0.86,
          freq: LYDIAN.E5,
          gain: 0.104 * s,
          atk: 0.007,
          pan: 0.26,
          wet: 0.46,
          air: 0.012 * s,
          warmth: 0.18,
          shimmer: true,
        });
        this.slenderTone(bus, { t: t + 0.125, dur: 0.72, freq: LYDIAN.B5, gain: 0.038 * s, atk: 0.028, pan: 0, wet: 0.52, air: 0.004 * s, warmth: 0.05 });
        break;

      case "drag": {
        const pickup = engaged !== null ? engaged : (this.dragEngaged = !this.dragEngaged);
        if (pickup) {
          this.slenderTone(bus, { t, dur: 0.34, freq: LYDIAN.A5, gain: 0.098 * s, atk: 0.002, pan, wet: 0.28, air: 0.014 * s, warmth: 0.12 });
        } else {
          this.slenderTone(bus, {
            t,
            dur: 0.36,
            freq: LYDIAN.E5,
            gain: 0.088 * s,
            atk: 0.0025,
            pan: clamp(pan + 0.08, -0.85, 0.85),
            wet: 0.28,
            air: 0.01 * s,
            warmth: 0.15,
          });
          this.slenderTone(bus, {
            t: t + 0.04,
            dur: 0.56,
            freq: LYDIAN.A4,
            gain: 0.105 * s,
            atk: 0.005,
            pan: clamp(pan - 0.08, -0.85, 0.85),
            wet: 0.36,
            air: 0.008 * s,
            warmth: 0.22,
          });
        }
        break;
      }

      case "hero":
        this.slenderTone(bus, { t: t + 0.03, dur: 1.65, freq: LYDIAN.D3, gain: 0.044 * s, atk: 0.08, pan: 0, wet: 0.38, air: 0, warmth: 0.08 });
        this.slenderTone(bus, {
          t,
          dur: 1.35,
          freq: LYDIAN.D4,
          gain: 0.132 * s,
          atk: 0.01,
          pan: -0.28,
          wet: 0.46,
          air: 0.014 * s,
          warmth: 0.28,
          shimmer: true,
        });
        this.slenderTone(bus, {
          t: t + 0.13,
          dur: 1.45,
          freq: LYDIAN.A4,
          gain: 0.122 * s,
          atk: 0.01,
          pan: 0.24,
          wet: 0.52,
          air: 0.014 * s,
          warmth: 0.22,
          shimmer: true,
        });
        this.slenderTone(bus, {
          t: t + 0.42,
          dur: 1.25,
          freq: LYDIAN.Fs5,
          gain: 0.098 * s,
          atk: 0.008,
          pan: 0.34,
          wet: 0.54,
          air: 0.014 * s,
          warmth: 0.14,
          shimmer: true,
        });
        this.slenderTone(bus, {
          t: t + 0.55,
          dur: 1.48,
          freq: LYDIAN.E5,
          gain: 0.094 * s,
          atk: 0.01,
          pan: -0.3,
          wet: 0.56,
          air: 0.01 * s,
          warmth: 0.15,
          shimmer: true,
        });
        break;
    }
  }

  // ---- Pack 3: FLIGHT ----

  private triggerFlight(cueId: StudioCueId, pan: number, step: number | null, engaged: boolean | null, scale: number, tierHit: boolean): void {
    const t = this.ctx!.currentTime + 0.002;
    const bus = this.flightBus!;
    const s = scale;

    switch (cueId) {
      case "hover":
        if (!this.checkHoverDebounce("flight")) return;
        this.flightHotas(bus, t, pan, 0.55 * s, false);
        this.flightAlloy(bus, { t: t + 0.006, dur: 0.036, f0: 870, ratios: [1.0, 2.76, 4.92], gain: 0.04 * s, pan, wet: 0.2 });
        break;

      case "click":
        this.flightHotas(bus, t, pan, 0.92 * s, true);
        this.avionicsTone(bus, { t: t + 0.024, freq: 1174.66, dur: 0.068, gain: 0.048 * s, pan, wet: 0.24 });
        break;

      case "open": {
        this.flightHotas(bus, t, pan, 0.85 * s, false);
        this.shapedNoise(bus, { t: t + 0.014, dur: 0.085, buf: "pink", fType: "bandpass", f0: 780, Q: 1.4, gain: 0.07 * s, pan: 0, wet: 0.24, atk: 0.012 });
        const dock = t + 0.056;
        this.subImpact(bus, { t: dock, dur: 0.16, f0: 124, f1: 36, gain: 0.34 * s, pan: 0, wet: 0.2, satHarmonic: 0.45 });
        this.flightHotas(bus, dock + 0.004, 0, 1.05 * s, true);
        this.avionicsTone(bus, { t: dock + 0.038, freq: 587.33, dur: 0.19, gain: 0.042 * s, pan: -0.15, wet: 0.32 });
        this.avionicsTone(bus, { t: dock + 0.038, freq: 880.0, dur: 0.22, gain: 0.038 * s, pan: 0.15, wet: 0.34 });
        break;
      }

      case "close": {
        this.flightHotas(bus, t, pan, 0.72 * s, false);
        this.shapedNoise(bus, {
          t: t + 0.012,
          dur: 0.095,
          buf: "pink",
          fType: "bandpass",
          f0: 1150,
          f1: 420,
          Q: 1.5,
          gain: 0.085 * s,
          pan: 0,
          wet: 0.22,
          atk: 0.008,
        });
        const seal = t + 0.068;
        this.subImpact(bus, { t: seal, dur: 0.145, f0: 108, f1: 34, gain: 0.32 * s, pan: 0, wet: 0.18, satHarmonic: 0.44 });
        this.flightDetent(bus, seal, 2250, 132, 0.0, 1.1 * s);
        break;
      }

      case "zoomIn": {
        const idx = step !== null ? step : (this.zoomStep = clamp(this.zoomStep + 1, 0, 9));
        const pitch = Math.pow(1.045, idx - 3);
        this.flightDetent(bus, t, 3350 * pitch, 185 * pitch, pan, 1.0 * s);
        if (tierHit || idx % 3 === 0) {
          this.avionicsTone(bus, { t: t + 0.028, freq: 880 * Math.pow(1.06, Math.floor(idx / 3)), dur: 0.072, gain: 0.028 * s, pan, wet: 0.26 });
        }
        break;
      }

      case "zoomOut": {
        const idx = step !== null ? step : (this.zoomStep = clamp(this.zoomStep - 1, 0, 9));
        const pitch = Math.pow(1.045, idx - 3);
        this.flightDetent(bus, t, 2750 * pitch, 155 * pitch, pan, 0.94 * s);
        break;
      }

      case "navForward": {
        const p0 = clamp(pan - 0.28, -0.85, 0.85);
        const p1 = clamp(pan + 0.28, -0.85, 0.85);
        this.flightDetent(bus, t, 2900, 148, p0, 0.78 * s);
        this.flightHotas(bus, t + 0.032, p1, 0.82 * s, false);
        this.avionicsTone(bus, { t: t + 0.056, freq: 1318.51, dur: 0.058, gain: 0.036 * s, pan: p1, wet: 0.24 });
        break;
      }

      case "navBack": {
        const p0 = clamp(pan + 0.28, -0.85, 0.85);
        const p1 = clamp(pan - 0.28, -0.85, 0.85);
        this.flightDetent(bus, t, 2550, 138, p0, 0.76 * s);
        this.flightHotas(bus, t + 0.032, p1, 0.76 * s, false);
        this.avionicsTone(bus, { t: t + 0.056, freq: 880.0, dur: 0.062, gain: 0.034 * s, pan: p1, wet: 0.24 });
        break;
      }

      case "navSwitch": {
        this.flightDetent(bus, t, 3100, 160, -0.32, 0.82 * s);
        this.flightDetent(bus, t + 0.028, 3180, 162, 0.0, 0.86 * s);
        this.flightDetent(bus, t + 0.056, 3260, 164, 0.32, 0.9 * s);
        const lock = t + 0.092;
        this.subImpact(bus, { t: lock, dur: 0.135, f0: 122, f1: 36, gain: 0.3 * s, pan: 0, wet: 0.18, satHarmonic: 0.48 });
        this.flightHotas(bus, lock + 0.003, 0, 1.0 * s, true);
        this.avionicsTone(bus, { t: lock + 0.036, freq: 880.0, dur: 0.11, gain: 0.042 * s, pan: 0, wet: 0.28 });
        break;
      }

      case "drag": {
        const pickup = engaged !== null ? engaged : (this.dragEngaged = !this.dragEngaged);
        if (pickup) {
          this.flightHotas(bus, t, pan, 0.95 * s, true);
          this.avionicsTone(bus, { t: t + 0.026, freq: 1046.5, dur: 0.054, gain: 0.038 * s, pan, wet: 0.22 });
        } else {
          this.subImpact(bus, { t, dur: 0.11, f0: 138, f1: 36, gain: 0.28 * s, pan, wet: 0.16, satHarmonic: 0.48 });
          this.flightHotas(bus, t + 0.006, pan, 1.05 * s, true);
        }
        break;
      }

      case "hero": {
        this.subImpact(bus, { t, dur: 0.11, f0: 175, f1: 42, gain: 0.34 * s, pan: 0, wet: 0.18, satHarmonic: 0.5 });
        this.flightHotas(bus, t + 0.004, 0, 1.08 * s, true);
        this.flightDetent(bus, t + 0.095, 3150, 165, -0.35, 0.92 * s);
        this.flightDetent(bus, t + 0.155, 3300, 170, 0.0, 0.96 * s);
        this.flightDetent(bus, t + 0.215, 3450, 175, 0.35, 1.0 * s);
        const lock = t + 0.295;
        this.subImpact(bus, { t: lock, dur: 0.15, f0: 122, f1: 34, gain: 0.34 * s, pan: 0, wet: 0.2, satHarmonic: 0.48 });
        this.flightHotas(bus, lock + 0.004, 0, 1.02 * s, true);
        this.avionicsTone(bus, { t: lock + 0.048, freq: 587.33, dur: 0.14, gain: 0.046 * s, pan: -0.18, wet: 0.3 });
        this.avionicsTone(bus, { t: lock + 0.145, freq: 880.0, dur: 0.24, gain: 0.048 * s, pan: 0.16, wet: 0.34 });
        this.avionicsTone(bus, { t: lock + 0.145, freq: 1174.66, dur: 0.26, gain: 0.032 * s, pan: 0.0, wet: 0.36 });
        break;
      }
    }
  }
}

// ---- Procedural Impulse Responses, Drive Curves & Noise Buffers ----

function makeDarkStageIR(ctx: AudioContext, duration: number): AudioBuffer {
  const sr = ctx.sampleRate;
  const len = Math.floor(sr * duration);
  const buf = ctx.createBuffer(2, len, sr);
  const earlyTaps: ReadonlyArray<readonly [number, number, number]> = [
    [0.007, 0.34, -0.25],
    [0.013, -0.28, 0.3],
    [0.022, 0.2, 0.18],
    [0.034, -0.15, -0.25],
  ];
  for (let ch = 0; ch < 2; ch++) {
    const d = buf.getChannelData(ch);
    let lp = 0;
    let lp2 = 0;
    for (let i = 0; i < len; i++) {
      const frac = i / len;
      const bright = 0.26 * (1 - frac * 0.78) + 0.04;
      const env = Math.exp(-frac * 5.2) * Math.min(1, i / (sr * 0.012));
      const n = Math.random() * 2 - 1;
      lp = lp * (1 - bright) + n * bright;
      lp2 = lp2 * 0.6 + lp * 0.4;
      d[i] = lp2 * env * 0.3;
    }
    for (const [sec, amp, bias] of earlyTaps) {
      const idx = Math.floor((sec + (ch === 1 ? 0.0012 : 0)) * sr);
      const g = amp * (ch === 0 ? 1 - bias * 0.3 : 1 + bias * 0.3);
      if (idx > 0 && idx < len - 2) d[idx] += g;
    }
  }
  return buf;
}

function makeSilkChamberIR(ctx: AudioContext, duration: number): AudioBuffer {
  const sr = ctx.sampleRate;
  const len = Math.floor(sr * duration);
  const preDelaySamples = Math.floor(sr * 0.016);
  const buf = ctx.createBuffer(2, len, sr);
  for (let ch = 0; ch < 2; ch++) {
    const d = buf.getChannelData(ch);
    let lp = 0;
    let hpPrev = 0;
    for (let i = preDelaySamples; i < len; i++) {
      const k = i - preDelaySamples;
      const frac = k / (len - preDelaySamples);
      const bloom = Math.min(1, k / (sr * 0.045));
      const decay = Math.exp(-frac * 5.8);
      const bright = 0.48 * (1 - frac * 0.58) + 0.1;
      const n = Math.random() * 2 - 1;
      lp = lp * (1 - bright) + n * bright;
      const airy = lp - hpPrev * 0.4;
      hpPrev = lp;
      d[i] = airy * bloom * decay * 0.26;
    }
  }
  return buf;
}

function makeBulkheadIR(ctx: AudioContext, duration: number): AudioBuffer {
  const sr = ctx.sampleRate;
  const len = Math.floor(sr * duration);
  const buf = ctx.createBuffer(2, len, sr);
  const earlyTaps: ReadonlyArray<readonly [number, number]> = [
    [2.2, 0.46],
    [5.6, -0.36],
    [10.8, 0.25],
    [17.6, -0.16],
  ];
  for (let ch = 0; ch < 2; ch++) {
    const d = buf.getChannelData(ch);
    let lp = 0;
    for (let i = 0; i < len; i++) {
      const env = Math.pow(Math.max(0, 1 - i / sr / duration), 3.8);
      lp = lp * 0.56 + (Math.random() * 2 - 1) * 0.44;
      d[i] = lp * env * 0.26;
    }
    for (const [ms, amp] of earlyTaps) {
      const idx = Math.floor((ms / 1000) * sr) + (ch === 0 ? 0 : Math.floor(sr * 0.00065));
      if (idx >= 0 && idx < len - 2) {
        d[idx] += amp;
        d[idx + 1] -= amp * 0.4;
      }
    }
  }
  return buf;
}

function makeAnalogDriveCurve(drive = 1.7, asym = 0.05): Float32Array<ArrayBuffer> {
  const n = 2048;
  const curve = new Float32Array(n);
  const norm = Math.tanh(drive);
  for (let i = 0; i < n; i++) {
    const x = (i * 2) / (n - 1) - 1;
    curve[i] = Math.tanh((x + asym * x * x) * drive) / norm;
  }
  return curve;
}

function makeWhiteNoise(ctx: AudioContext, seconds: number): AudioBuffer {
  const len = Math.floor(ctx.sampleRate * seconds);
  const buf = ctx.createBuffer(2, len, ctx.sampleRate);
  for (let ch = 0; ch < 2; ch++) {
    const d = buf.getChannelData(ch);
    for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
  }
  return buf;
}

function makePinkNoise(ctx: AudioContext, seconds: number): AudioBuffer {
  const len = Math.floor(ctx.sampleRate * seconds);
  const buf = ctx.createBuffer(2, len, ctx.sampleRate);
  for (let ch = 0; ch < 2; ch++) {
    const d = buf.getChannelData(ch);
    let b0 = 0;
    let b1 = 0;
    let b2 = 0;
    let b3 = 0;
    let b4 = 0;
    let b5 = 0;
    let b6 = 0;
    for (let i = 0; i < len; i++) {
      const w = Math.random() * 2 - 1;
      b0 = 0.99886 * b0 + w * 0.0555179;
      b1 = 0.99332 * b1 + w * 0.0750759;
      b2 = 0.969 * b2 + w * 0.153852;
      b3 = 0.8665 * b3 + w * 0.3104856;
      b4 = 0.55 * b4 + w * 0.5329522;
      b5 = -0.7616 * b5 - w * 0.016898;
      d[i] = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + w * 0.5362) * 0.12;
      b6 = w * 0.115926;
    }
  }
  return buf;
}

function clamp(v: number, lo: number, hi: number): number {
  return Math.max(lo, Math.min(hi, v));
}

function clamp01(v: number): number {
  return Math.max(0, Math.min(1, v));
}
