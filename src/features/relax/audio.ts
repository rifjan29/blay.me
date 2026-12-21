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
    label: "Lo-fi Chord Drone",
    description: "Slow triangle-wave chords through a warm low-pass.",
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
  color: "pink" | "brown",
  seconds = 2.5,
): AudioBuffer {
  const length = Math.max(
    1,
    Math.floor(context.sampleRate * Math.max(0.5, seconds)),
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
  private sources: AudioScheduledSourceNode[] = [];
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
      this.master.gain.setValueAtTime(this.volume, this.context.currentTime);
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
    this.sources.push(source);
    source.start();
    return source;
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
    this.sources = [];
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
    const filter = this.trackNode(context.createBiquadFilter());
    filter.type = "lowpass";
    filter.frequency.setValueAtTime(1100, context.currentTime);
    filter.Q.setValueAtTime(0.7, context.currentTime);

    const chordGain = this.trackNode(context.createGain());
    chordGain.gain.setValueAtTime(0.11, context.currentTime);
    filter.connect(chordGain);
    chordGain.connect(master);

    const chords = [
      [110, 164.81, 220, 277.18],
      [87.31, 130.81, 174.61, 220],
      [130.81, 196, 261.63, 329.63],
      [98, 146.83, 196, 246.94],
    ];
    const oscillators = chords[0].map((frequency, index) => {
      const oscillator = this.trackNode(context.createOscillator());
      oscillator.type = index % 2 === 0 ? "triangle" : "sine";
      oscillator.frequency.setValueAtTime(frequency, context.currentTime);
      oscillator.detune.setValueAtTime(index % 2 === 0 ? -4 : 4, context.currentTime);
      const voiceGain = this.trackNode(context.createGain());
      voiceGain.gain.setValueAtTime(0.32 / (index + 1), context.currentTime);
      oscillator.connect(voiceGain);
      voiceGain.connect(filter);
      this.startSource(oscillator);
      return oscillator;
    });

    let chordIndex = 0;
    this.trackInterval(() => {
      chordIndex = (chordIndex + 1) % chords.length;
      const chord = chords[chordIndex];
      oscillators.forEach((oscillator, index) => {
        oscillator.frequency.setTargetAtTime(
          chord[index],
          context.currentTime,
          0.5,
        );
      });
    }, 7_000);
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
    rainGain.gain.setValueAtTime(0.24, context.currentTime);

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
    lowpass.frequency.setValueAtTime(480, context.currentTime);
    lowpass.Q.setValueAtTime(0.4, context.currentTime);

    const waveGain = this.trackNode(context.createGain());
    waveGain.gain.setValueAtTime(0.085, context.currentTime);

    const lfo = this.trackNode(context.createOscillator());
    lfo.type = "sine";
    lfo.frequency.setValueAtTime(0.085, context.currentTime);
    const lfoGain = this.trackNode(context.createGain());
    lfoGain.gain.setValueAtTime(0.075, context.currentTime);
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
    bandpass.frequency.setValueAtTime(680, context.currentTime);
    bandpass.Q.setValueAtTime(0.85, context.currentTime);

    const breezeGain = this.trackNode(context.createGain());
    breezeGain.gain.setValueAtTime(0.075, context.currentTime);

    const lfo = this.trackNode(context.createOscillator());
    lfo.type = "sine";
    lfo.frequency.setValueAtTime(0.11, context.currentTime);
    const lfoGain = this.trackNode(context.createGain());
    lfoGain.gain.setValueAtTime(0.055, context.currentTime);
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
