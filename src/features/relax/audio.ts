/**
 * Procedural ambient audio using Web Audio API only.
 *
 * No audio file is fetched and no AudioContext is created until the user
 * explicitly starts playback. Every node, source, and interval is tracked so
 * pause/exit/dispose leaves no sound running.
 */

export type SoundscapeId =
  | "lofi-chords"
  | "forest-rain"
  | "ocean-waves"
  | "lake-breeze";

export const SOUNDSCAPES: ReadonlyArray<{
  id: SoundscapeId;
  label: string;
  description: string;
}> = [
  {
    id: "lofi-chords",
    label: "Lo-fi Chill Beats",
    description: "Warm electric-piano jazz chords with a soft 72 BPM groove.",
  },
  {
    id: "forest-rain",
    label: "Forest Rain",
    description: "Filtered pink noise for steady rainfall.",
  },
  {
    id: "ocean-waves",
    label: "Ocean Waves",
    description: "Brown noise with a slow low-pass swell.",
  },
  {
    id: "lake-breeze",
    label: "Lake Breeze",
    description: "Soft pink noise drifting through a band-pass filter.",
  },
];

export const DEFAULT_SOUNDSCAPE: SoundscapeId = "lofi-chords";

// 72 BPM chillhop eighth-note grid (60_000 / 72 / 2 ≈ 417ms)
const LOFI_STEP_MS = 417;

// Warm IV–iii–ii–I jazz 9th progression voiced in an audible laptop-friendly register.
const LOFI_CHORDS: ReadonlyArray<{
  bass: number;
  notes: readonly number[];
}> = [
  // Fmaj9
  { bass: 87.31, notes: [174.61, 220.0, 261.63, 329.63, 392.0] },
  // Em7
  { bass: 82.41, notes: [164.81, 196.0, 246.94, 293.66, 392.0] },
  // Dm9
  { bass: 73.42, notes: [146.83, 174.61, 220.0, 261.63, 329.63] },
  // Cmaj9
  { bass: 65.41, notes: [130.81, 196.0, 246.94, 293.66, 329.63] },
];

// Gentle C-major pentatonic melody accents across the 32-step (4-bar) cycle.
const LOFI_MELODY: Readonly<Record<number, number>> = {
  2: 659.25, // E5
  5: 587.33, // D5
  7: 523.25, // C5
  11: 587.33, // D5
  14: 440.0, // A4
  18: 523.25, // C5
  21: 659.25, // E5
  23: 587.33, // D5
  26: 523.25, // C5
  29: 392.0, // G4
};

function clampVolume(value: number): number {
  if (!Number.isFinite(value)) return 0.6;
  return Math.max(0, Math.min(1, value));
}

type AudioContextConstructor = new () => AudioContext;

function audioContextConstructor(): AudioContextConstructor | null {
  if (typeof window === "undefined") return null;
  const scoped = window as typeof window & {
    webkitAudioContext?: AudioContextConstructor;
  };
  return window.AudioContext ?? scoped.webkitAudioContext ?? null;
}

function createNoiseBuffer(
  context: AudioContext,
  color: "pink" | "brown" | "vinyl",
  seconds = 2.5,
): AudioBuffer {
  const length = Math.max(
    1,
    Math.floor(context.sampleRate * Math.max(0.2, seconds)),
  );
  const buffer = context.createBuffer(1, length, context.sampleRate);
  const data = buffer.getChannelData(0);

  if (color === "brown") {
    let last = 0;
    for (let index = 0; index < length; index += 1) {
      const white = Math.random() * 2 - 1;
      last = (last + 0.02 * white) / 1.02;
      data[index] = Math.max(-1, Math.min(1, last * 3.2));
    }
    return buffer;
  }

  if (color === "vinyl") {
    let hiss = 0;
    for (let index = 0; index < length; index += 1) {
      const white = Math.random() * 2 - 1;
      hiss = hiss * 0.84 + white * 0.16;
      const crackle = Math.random() < 0.00055 ? (Math.random() * 2 - 1) * 0.65 : 0;
      data[index] = Math.max(-1, Math.min(1, hiss * 0.14 + crackle));
    }
    return buffer;
  }

  // Paul Kellet's economy pink-noise filter.
  let b0 = 0;
  let b1 = 0;
  let b2 = 0;
  for (let index = 0; index < length; index += 1) {
    const white = Math.random() * 2 - 1;
    b0 = 0.99765 * b0 + white * 0.099046;
    b1 = 0.963 * b1 + white * 0.2965164;
    b2 = 0.57 * b2 + white * 1.0526913;
    const pink = (b0 + b1 + b2 + white * 0.1848) * 0.11;
    data[index] = Math.max(-1, Math.min(1, pink));
  }
  return buffer;
}

export class AmbientAudioEngine {
  private context: AudioContext | null = null;
  private master: GainNode | null = null;
  private sources = new Set<AudioScheduledSourceNode>();
  private nodes: AudioNode[] = [];
  private intervals: number[] = [];
  private playing = false;
  private volume: number;
  private soundscape: SoundscapeId;

  constructor(volume: number, soundscape: SoundscapeId = DEFAULT_SOUNDSCAPE) {
    this.volume = clampVolume(volume);
    this.soundscape = soundscape;
  }

  get isPlaying(): boolean {
    return this.playing;
  }

  get hasContext(): boolean {
    return this.context !== null;
  }

  setVolume(volume: number): void {
    this.volume = clampVolume(volume);
    if (this.context && this.master) {
      this.master.gain.setTargetAtTime(
        this.volume,
        this.context.currentTime,
        0.03,
      );
    }
  }

  setSoundscape(soundscape: SoundscapeId): void {
    if (this.soundscape === soundscape) return;
    this.soundscape = soundscape;
    if (this.playing && this.context) {
      this.stopGraph();
      try {
        this.buildGraph(this.context);
      } catch (error) {
        this.stopGraph();
        this.playing = false;
        throw error;
      }
    }
  }

  async play(): Promise<void> {
    if (this.playing) return;
    const context = this.ensureContext();
    if (context.state === "suspended") {
      await context.resume();
    }
    if (this.context !== context) return;
    if (this.playing) return;
    try {
      this.buildGraph(context);
      this.playing = true;
    } catch (error) {
      this.stopGraph();
      throw error;
    }
  }

  pause(): void {
    this.stopGraph();
    this.playing = false;
    if (this.context && this.context.state === "running") {
      void this.context.suspend().catch(() => {
        /* Suspension failure leaves the silent graph disconnected. */
      });
    }
  }

  dispose(): void {
    this.stopGraph();
    this.playing = false;
    const context = this.context;
    this.context = null;
    this.master?.disconnect();
    this.master = null;
    if (context) {
      if (typeof context.close === "function") {
        void context.close().catch(() => {
          /* Context may already be closed by the WebView. */
        });
      }
    }
  }

  private ensureContext(): AudioContext {
    if (this.context && this.master) return this.context;
    const Constructor = audioContextConstructor();
    if (!Constructor) {
      throw new Error("Web Audio is not available in this desktop runtime.");
    }
    const context = new Constructor();
    const master = context.createGain();
    master.gain.setValueAtTime(this.volume, context.currentTime);
    master.connect(context.destination);
    this.context = context;
    this.master = master;
    return context;
  }

  private trackNode<T extends AudioNode>(node: T): T {
    this.nodes.push(node);
    return node;
  }

  private startSource<T extends AudioScheduledSourceNode>(source: T): T {
    this.sources.add(source);
    source.start();
    return source;
  }

  /**
   * Starts a short-lived note or percussion hit and auto-prunes it on end
   * while remaining stoppable instantaneously if the user pauses or switches.
   */
  private startOneShot<T extends AudioScheduledSourceNode>(
    source: T,
    when: number,
    stopAt: number,
    cleanupNodes: AudioNode[] = [],
  ): void {
    this.sources.add(source);
    source.onended = () => {
      this.sources.delete(source);
      try {
        source.disconnect();
      } catch {
        /* Safe to ignore during teardown. */
      }
      for (const node of cleanupNodes) {
        try {
          node.disconnect();
        } catch {
          /* Safe to ignore during teardown. */
        }
      }
    };
    source.start(when);
    source.stop(stopAt);
  }

  private trackInterval(callback: () => void, periodMs: number): void {
    const timer = window.setInterval(callback, periodMs);
    this.intervals.push(timer);
  }

  private stopGraph(): void {
    for (const timer of this.intervals) {
      window.clearInterval(timer);
    }
    this.intervals = [];
    for (const source of this.sources) {
      source.onended = null;
      try {
        source.stop();
      } catch {
        /* A source that never started or already stopped is safe to ignore. */
      }
      try {
        source.disconnect();
      } catch {
        /* Disconnect is best-effort during cleanup. */
      }
    }
    this.sources.clear();
    for (const node of this.nodes) {
      try {
        node.disconnect();
      } catch {
        /* Disconnect is best-effort during cleanup. */
      }
    }
    this.nodes = [];
  }

  private buildGraph(context: AudioContext): void {
    const master = this.master;
    if (!master) {
      throw new Error("Audio output is not initialized.");
    }
    switch (this.soundscape) {
      case "lofi-chords":
        this.buildLofiChords(context, master);
        break;
      case "forest-rain":
        this.buildRain(context, master);
        break;
      case "ocean-waves":
        this.buildOcean(context, master);
        break;
      case "lake-breeze":
        this.buildBreeze(context, master);
        break;
    }
  }

  private buildLofiChords(context: AudioContext, master: GainNode): void {
    const now = context.currentTime;

    // Warm tape low-pass bus so chords, drums, and Rhodes plucks sit together.
    const warmFilter = this.trackNode(context.createBiquadFilter());
    warmFilter.type = "lowpass";
    warmFilter.frequency.setValueAtTime(2_350, now);
    warmFilter.Q.setValueAtTime(0.65, now);

    const busGain = this.trackNode(context.createGain());
    busGain.gain.setValueAtTime(0.001, now);
    busGain.gain.setTargetAtTime(0.46, now, 0.25);

    warmFilter.connect(busGain);
    busGain.connect(master);

    // Subtle vinyl warmth texture (runs quietly underneath the groove).
    const vinylSource = this.trackNode(context.createBufferSource());
    vinylSource.buffer = createNoiseBuffer(context, "vinyl", 3.0);
    vinylSource.loop = true;

    const vinylHp = this.trackNode(context.createBiquadFilter());
    vinylHp.type = "highpass";
    vinylHp.frequency.setValueAtTime(950, now);

    const vinylGain = this.trackNode(context.createGain());
    vinylGain.gain.setValueAtTime(0.045, now);

    vinylSource.connect(vinylHp);
    vinylHp.connect(vinylGain);
    vinylGain.connect(warmFilter);
    this.startSource(vinylSource);

    // Warm sustained Rhodes pad bed (audible immediately on Play).
    const padFilter = this.trackNode(context.createBiquadFilter());
    padFilter.type = "lowpass";
    padFilter.frequency.setValueAtTime(1_350, now);
    padFilter.Q.setValueAtTime(0.6, now);

    const padGain = this.trackNode(context.createGain());
    padGain.gain.setValueAtTime(0.24, now);
    padFilter.connect(padGain);
    padGain.connect(warmFilter);

    const initialChord = LOFI_CHORDS[0].notes;
    const padOscillators = initialChord.map((frequency, index) => {
      const osc = this.trackNode(context.createOscillator());
      osc.type = index % 2 === 0 ? "triangle" : "sine";
      osc.frequency.setValueAtTime(frequency, now);
      osc.detune.setValueAtTime(index % 2 === 0 ? -5 : 5, now);
      const voiceGain = this.trackNode(context.createGain());
      voiceGain.gain.setValueAtTime(0.24 / (1 + index * 0.25), now);
      osc.connect(voiceGain);
      voiceGain.connect(padFilter);
      this.startSource(osc);
      return osc;
    });

    // Pre-bake tiny percussion noise buffers once per playback session.
    const snareBuffer = createNoiseBuffer(context, "pink", 0.22);
    const hatBuffer = createNoiseBuffer(context, "pink", 0.08);

    const triggerRhodesNote = (
      freq: number,
      at: number,
      peak: number,
      decaySec: number,
    ) => {
      const fundamental = context.createOscillator();
      fundamental.type = "triangle";
      fundamental.frequency.setValueAtTime(freq, at);
      fundamental.detune.setValueAtTime((Math.random() - 0.5) * 6, at);

      const tine = context.createOscillator();
      tine.type = "sine";
      tine.frequency.setValueAtTime(freq * 2, at);

      const tineGain = context.createGain();
      tineGain.gain.setValueAtTime(peak * 0.28, at);
      tineGain.gain.setTargetAtTime(0.0005, at + 0.02, 0.14);

      const env = context.createGain();
      env.gain.setValueAtTime(0.0005, at);
      env.gain.setTargetAtTime(peak, at, 0.015);
      env.gain.setTargetAtTime(0.0005, at + 0.06, decaySec);

      fundamental.connect(env);
      tine.connect(tineGain);
      tineGain.connect(env);
      env.connect(warmFilter);

      const stopAt = at + decaySec * 3.8 + 0.12;
      this.startOneShot(fundamental, at, stopAt, [env]);
      this.startOneShot(tine, at, stopAt, [tineGain]);
    };

    const triggerChordStrum = (notes: readonly number[], at: number, soft: boolean) => {
      const gainScale = soft ? 0.085 : 0.13;
      const decay = soft ? 0.55 : 0.85;
      notes.forEach((freq, idx) => {
        triggerRhodesNote(freq, at + idx * 0.018, gainScale, decay);
      });
    };

    const triggerBass = (freq: number, at: number) => {
      const sub = context.createOscillator();
      sub.type = "sine";
      sub.frequency.setValueAtTime(freq, at);

      // Gentle upper octave so bass stays warm on small laptop speakers.
      const body = context.createOscillator();
      body.type = "triangle";
      body.frequency.setValueAtTime(freq * 2, at);

      const bodyGain = context.createGain();
      bodyGain.gain.setValueAtTime(0.32, at);

      const bassFilter = context.createBiquadFilter();
      bassFilter.type = "lowpass";
      bassFilter.frequency.setValueAtTime(340, at);

      const env = context.createGain();
      env.gain.setValueAtTime(0.0005, at);
      env.gain.setTargetAtTime(0.24, at, 0.02);
      env.gain.setTargetAtTime(0.0005, at + 0.12, 0.45);

      sub.connect(bassFilter);
      body.connect(bodyGain);
      bodyGain.connect(bassFilter);
      bassFilter.connect(env);
      env.connect(warmFilter);

      const stopAt = at + 1.4;
      this.startOneShot(sub, at, stopAt, [bassFilter, env]);
      this.startOneShot(body, at, stopAt, [bodyGain]);
    };

    const triggerKick = (at: number, velocity = 1) => {
      const osc = context.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(118, at);
      osc.frequency.setTargetAtTime(46, at, 0.032);

      const env = context.createGain();
      env.gain.setValueAtTime(0.34 * velocity, at);
      env.gain.setTargetAtTime(0.0005, at + 0.015, 0.075);

      osc.connect(env);
      env.connect(warmFilter);
      this.startOneShot(osc, at, at + 0.34, [env]);
    };

    const triggerSnare = (at: number) => {
      const noise = context.createBufferSource();
      noise.buffer = snareBuffer;

      const bp = context.createBiquadFilter();
      bp.type = "bandpass";
      bp.frequency.setValueAtTime(1_450, at);
      bp.Q.setValueAtTime(0.9, at);

      const env = context.createGain();
      env.gain.setValueAtTime(0.19, at);
      env.gain.setTargetAtTime(0.0005, at + 0.01, 0.055);

      noise.connect(bp);
      bp.connect(env);
      env.connect(warmFilter);
      this.startOneShot(noise, at, at + 0.22, [bp, env]);
    };

    const triggerHat = (at: number, accented: boolean) => {
      const noise = context.createBufferSource();
      noise.buffer = hatBuffer;

      const hp = context.createBiquadFilter();
      hp.type = "highpass";
      hp.frequency.setValueAtTime(5_400, at);

      const env = context.createGain();
      env.gain.setValueAtTime(accented ? 0.085 : 0.048, at);
      env.gain.setTargetAtTime(0.0005, at + 0.005, 0.022);

      noise.connect(hp);
      hp.connect(env);
      env.connect(warmFilter);
      this.startOneShot(noise, at, at + 0.08, [hp, env]);
    };

    let step = 0;
    const playStep = () => {
      const t = context.currentTime + 0.01;
      const barIndex = Math.floor(step / 8) % LOFI_CHORDS.length;
      const beatStep = step % 8;
      const chord = LOFI_CHORDS[barIndex];

      // Glide warm pad bed smoothly at the start of every bar.
      if (beatStep === 0) {
        padOscillators.forEach((osc, index) => {
          osc.frequency.setTargetAtTime(chord.notes[index], t, 0.18);
        });
        triggerChordStrum(chord.notes, t, false);
        triggerBass(chord.bass, t);
      } else if (beatStep === 5) {
        // Gentle syncopated Rhodes re-voicing for chillhop sway.
        triggerChordStrum(chord.notes, t + 0.02, true);
      }

      if (beatStep === 4) {
        triggerBass(chord.bass, t);
      }

      // Soft lo-fi boom-bap pattern with laid-back swing on odd eighth notes.
      const swing = beatStep % 2 === 1 ? 0.026 : 0;
      if (beatStep === 0) {
        triggerKick(t, 1);
      } else if (beatStep === 5) {
        triggerKick(t + swing, 0.72);
      }
      if (beatStep === 2 || beatStep === 6) {
        triggerSnare(t + 0.008);
      }
      if (beatStep !== 3) {
        triggerHat(t + swing, beatStep % 2 === 0);
      }

      const melodyFreq = LOFI_MELODY[step % 32];
      if (melodyFreq !== undefined) {
        triggerRhodesNote(melodyFreq, t + swing, 0.145, 0.62);
      }

      step = (step + 1) % 32;
    };

    // Start beat 1 immediately so the user hears the groove right away.
    playStep();
    this.trackInterval(playStep, LOFI_STEP_MS);
  }

  private buildRain(context: AudioContext, master: GainNode): void {
    const source = this.trackNode(context.createBufferSource());
    source.buffer = createNoiseBuffer(context, "pink", 2.5);
    source.loop = true;

    const highpass = this.trackNode(context.createBiquadFilter());
    highpass.type = "highpass";
    highpass.frequency.setValueAtTime(220, context.currentTime);

    const bandpass = this.trackNode(context.createBiquadFilter());
    bandpass.type = "bandpass";
    bandpass.frequency.setValueAtTime(1_250, context.currentTime);
    bandpass.Q.setValueAtTime(0.55, context.currentTime);

    const rainGain = this.trackNode(context.createGain());
    rainGain.gain.setValueAtTime(0.26, context.currentTime);

    source.connect(highpass);
    highpass.connect(bandpass);
    bandpass.connect(rainGain);
    rainGain.connect(master);
    this.startSource(source);
  }

  private buildOcean(context: AudioContext, master: GainNode): void {
    const source = this.trackNode(context.createBufferSource());
    source.buffer = createNoiseBuffer(context, "brown", 3);
    source.loop = true;

    const lowpass = this.trackNode(context.createBiquadFilter());
    lowpass.type = "lowpass";
    lowpass.frequency.setValueAtTime(520, context.currentTime);
    lowpass.Q.setValueAtTime(0.42, context.currentTime);

    const waveGain = this.trackNode(context.createGain());
    waveGain.gain.setValueAtTime(0.15, context.currentTime);

    const lfo = this.trackNode(context.createOscillator());
    lfo.type = "sine";
    lfo.frequency.setValueAtTime(0.085, context.currentTime);
    const lfoGain = this.trackNode(context.createGain());
    lfoGain.gain.setValueAtTime(0.085, context.currentTime);
    lfo.connect(lfoGain);
    lfoGain.connect(waveGain.gain);

    source.connect(lowpass);
    lowpass.connect(waveGain);
    waveGain.connect(master);
    this.startSource(source);
    this.startSource(lfo);
  }

  private buildBreeze(context: AudioContext, master: GainNode): void {
    const source = this.trackNode(context.createBufferSource());
    source.buffer = createNoiseBuffer(context, "pink", 3);
    source.loop = true;

    const highpass = this.trackNode(context.createBiquadFilter());
    highpass.type = "highpass";
    highpass.frequency.setValueAtTime(180, context.currentTime);

    const bandpass = this.trackNode(context.createBiquadFilter());
    bandpass.type = "bandpass";
    bandpass.frequency.setValueAtTime(720, context.currentTime);
    bandpass.Q.setValueAtTime(0.8, context.currentTime);

    const breezeGain = this.trackNode(context.createGain());
    breezeGain.gain.setValueAtTime(0.14, context.currentTime);

    const lfo = this.trackNode(context.createOscillator());
    lfo.type = "sine";
    lfo.frequency.setValueAtTime(0.11, context.currentTime);
    const lfoGain = this.trackNode(context.createGain());
    lfoGain.gain.setValueAtTime(0.06, context.currentTime);
    lfo.connect(lfoGain);
    lfoGain.connect(breezeGain.gain);

    source.connect(highpass);
    highpass.connect(bandpass);
    bandpass.connect(breezeGain);
    breezeGain.connect(master);
    this.startSource(source);
    this.startSource(lfo);
  }
}
