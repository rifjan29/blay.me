import { BlayMascot3D, type MascotMood } from "./BlayMascot3D";

interface BlayMarkProps {
  size?: number;
  mood?: MascotMood;
}

/** Brand mascot emblem; the accessible name is provided by surrounding text. */
export function BlayMark({ size = 36, mood = "chill" }: BlayMarkProps) {
  return (
    <span
      aria-hidden="true"
      className="grid shrink-0 place-items-center"
      style={{ width: size, height: size }}
    >
      <BlayMascot3D size={size} mood={mood} />
    </span>
  );
}
