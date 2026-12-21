import forestImg from "../../assets/relax/forest.webp";
import lakeImg from "../../assets/relax/lake.webp";
import mountainImg from "../../assets/relax/mountain.webp";
import oceanImg from "../../assets/relax/ocean.webp";
import rainImg from "../../assets/relax/rain.webp";
import type { SceneId } from "./scenes";

const SCENE_WALLPAPERS: ReadonlyArray<{
  id: SceneId;
  src: string;
  objectPosition: string;
}> = [
  { id: "forest", src: forestImg, objectPosition: "center 48%" },
  { id: "mountain", src: mountainImg, objectPosition: "center 44%" },
  { id: "ocean", src: oceanImg, objectPosition: "center 56%" },
  { id: "rain", src: rainImg, objectPosition: "center 42%" },
  { id: "lake", src: lakeImg, objectPosition: "center 52%" },
];

const RAIN_STREAKS = Array.from({ length: 34 }, (_, index) => {
  const x = (index * 61 + 29) % 1200;
  const y = (index * 97 + 19) % 800;
  const length = 26 + (index % 4) * 8;
  return { x, y, length };
});

function RainMistOverlay() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 1200 800"
      preserveAspectRatio="xMidYMid slice"
      className="pointer-events-none absolute inset-0 h-full w-full opacity-55"
    >
      <g
        className="relax-motion relax-rain"
        stroke="var(--relax-rain-streak)"
        strokeWidth="1.25"
        strokeLinecap="round"
      >
        {RAIN_STREAKS.map((drop, index) => (
          <line
            key={`rain-a-${index}`}
            x1={drop.x}
            y1={drop.y}
            x2={drop.x - 8}
            y2={drop.y + drop.length}
          />
        ))}
      </g>
      <g
        className="relax-motion relax-rain-slow"
        stroke="var(--relax-rain-streak)"
        strokeOpacity="0.6"
        strokeWidth="1"
        strokeLinecap="round"
      >
        {RAIN_STREAKS.filter((_, index) => index % 2 === 0).map(
          (drop, index) => (
            <line
              key={`rain-b-${index}`}
              x1={drop.x + 28}
              y1={drop.y + 18}
              x2={drop.x + 20}
              y2={drop.y + 18 + drop.length * 0.78}
            />
          ),
        )}
      </g>
    </svg>
  );
}

export function RelaxScene({ scene }: { scene: SceneId }) {
  return (
    <div
      aria-hidden="true"
      className="relative h-full w-full overflow-hidden bg-[var(--relax-backdrop)]"
    >
      {SCENE_WALLPAPERS.map((item) => {
        const active = item.id === scene;
        return (
          <img
            key={item.id}
            src={item.src}
            alt=""
            decoding="async"
            draggable={false}
            fetchPriority={active ? "high" : "low"}
            style={{ objectPosition: item.objectPosition }}
            className={[
              "absolute inset-0 h-full w-full select-none object-cover transition-opacity duration-700 ease-out",
              active
                ? "relax-motion relax-kenburns opacity-100"
                : "opacity-0",
            ].join(" ")}
          />
        );
      })}
      {scene === "rain" ? <RainMistOverlay /> : null}
    </div>
  );
}
