import { useId } from "react";
import type { SceneId } from "./scenes";

function Gradient({ id, stops, vertical = true }: {
  id: string;
  stops: Array<{ offset: string; color: string; opacity?: number }>;
  vertical?: boolean;
}) {
  return (
    <linearGradient
      id={id}
      x1="0"
      y1="0"
      x2={vertical ? "0" : "1"}
      y2={vertical ? "1" : "0"}
    >
      {stops.map((stop) => (
        <stop
          key={`${stop.offset}-${stop.color}`}
          offset={stop.offset}
          stopColor={stop.color}
          stopOpacity={stop.opacity ?? 1}
        />
      ))}
    </linearGradient>
  );
}

function Pine({
  x,
  y,
  scale,
  tone,
  opacity,
}: {
  x: number;
  y: number;
  scale: number;
  tone: string;
  opacity: number;
}) {
  return (
    <g transform={`translate(${x} ${y}) scale(${scale})`} opacity={opacity}>
      <rect x="-5" y="-18" width="10" height="36" rx="2" fill="var(--tertiary)" />
      <path d="M0 -150 L48 -72 L-48 -72 Z" fill={tone} />
      <path d="M0 -118 L62 -30 L-62 -30 Z" fill={tone} />
      <path d="M0 -82 L76 14 L-76 14 Z" fill={tone} />
    </g>
  );
}

function ForestScene({ uid }: { uid: string }) {
  const sky = `relax-sky-${uid}`;
  const mist = `relax-mist-${uid}`;
  const hill = `relax-hill-${uid}`;
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 1200 800"
      preserveAspectRatio="xMidYMid slice"
      className="h-full w-full"
    >
      <defs>
        <Gradient
          id={sky}
          stops={[
            { offset: "0%", color: "var(--surface-base)" },
            { offset: "48%", color: "var(--secondary)", opacity: 0.28 },
            { offset: "100%", color: "var(--accent)", opacity: 0.32 },
          ]}
        />
        <Gradient
          id={hill}
          stops={[
            { offset: "0%", color: "var(--accent)", opacity: 0.34 },
            { offset: "100%", color: "var(--surface-base)", opacity: 0.92 },
          ]}
        />
        <Gradient
          id={mist}
          stops={[
            { offset: "0%", color: "var(--text-primary)", opacity: 0 },
            { offset: "50%", color: "var(--text-primary)", opacity: 0.16 },
            { offset: "100%", color: "var(--text-primary)", opacity: 0 },
          ]}
        />
      </defs>
      <rect width="1200" height="800" fill={`url(#${sky})`} />
      <circle cx="890" cy="190" r="82" fill="var(--warn)" opacity="0.32" />
      <circle cx="890" cy="190" r="150" fill="var(--warn)" opacity="0.08" />
      <path
        d="M0 430 L170 320 L310 410 L470 270 L640 430 L790 350 L980 450 L1200 330 L1200 800 L0 800 Z"
        fill="var(--tertiary)"
        opacity="0.24"
      />
      <path
        d="M0 510 C180 430 320 480 470 520 C640 565 780 450 940 485 C1060 510 1140 545 1200 560 L1200 800 L0 800 Z"
        fill={`url(#${hill})`}
      />
      <g opacity="0.5">
        {[
          [90, 610, 0.72],
          [220, 590, 0.9],
          [360, 630, 0.68],
          [510, 600, 0.82],
          [660, 640, 0.7],
          [810, 610, 0.86],
          [960, 645, 0.66],
          [1110, 620, 0.8],
        ].map(([x, y, scale], index) => (
          <Pine
            key={`far-${index}`}
            x={x}
            y={y}
            scale={scale}
            tone="var(--tertiary)"
            opacity={0.42}
          />
        ))}
      </g>
      <rect x="0" y="470" width="1200" height="190" fill={`url(#${mist})`} />
      <g className="relax-motion relax-sway">
        {[
          [50, 720, 1.25],
          [230, 735, 1.5],
          [430, 715, 1.15],
          [700, 730, 1.45],
          [940, 720, 1.3],
          [1140, 740, 1.55],
        ].map(([x, y, scale], index) => (
          <Pine
            key={`near-${index}`}
            x={x}
            y={y}
            scale={scale}
            tone="var(--accent)"
            opacity={0.72}
          />
        ))}
      </g>
      <path
        d="M0 720 C240 690 390 730 620 705 C820 684 1010 725 1200 700 L1200 800 L0 800 Z"
        fill="var(--surface-base)"
        opacity="0.86"
      />
      <g fill="var(--accent-bright)" opacity="0.55">
        {[
          [170, 560],
          [430, 500],
          [740, 560],
          [1010, 520],
          [315, 670],
          [850, 660],
        ].map(([cx, cy], index) => (
          <circle key={`glow-${index}`} cx={cx} cy={cy} r="2.5" className="relax-motion relax-drift" />
        ))}
      </g>
    </svg>
  );
}

function MountainScene({ uid }: { uid: string }) {
  const sky = `relax-sky-${uid}`;
  const lake = `relax-lake-${uid}`;
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 1200 800"
      preserveAspectRatio="xMidYMid slice"
      className="h-full w-full"
    >
      <defs>
        <Gradient
          id={sky}
          stops={[
            { offset: "0%", color: "var(--surface-base)" },
            { offset: "45%", color: "var(--secondary)", opacity: 0.24 },
            { offset: "100%", color: "var(--warn)", opacity: 0.22 },
          ]}
        />
        <Gradient
          id={lake}
          stops={[
            { offset: "0%", color: "var(--secondary)", opacity: 0.44 },
            { offset: "100%", color: "var(--surface-base)", opacity: 0.92 },
          ]}
        />
      </defs>
      <rect width="1200" height="800" fill={`url(#${sky})`} />
      <circle cx="260" cy="185" r="72" fill="var(--warn)" opacity="0.42" />
      <circle cx="260" cy="185" r="132" fill="var(--warn)" opacity="0.1" />
      <g className="relax-motion relax-drift">
        <ellipse cx="710" cy="190" rx="170" ry="34" fill="var(--text-primary)" opacity="0.08" />
        <ellipse cx="840" cy="215" rx="130" ry="26" fill="var(--text-primary)" opacity="0.07" />
      </g>
      <path
        d="M0 560 L170 400 L300 500 L470 310 L610 480 L760 350 L920 510 L1060 390 L1200 540 L1200 800 L0 800 Z"
        fill="var(--tertiary)"
        opacity="0.38"
      />
      <path
        d="M0 620 L190 470 L360 590 L560 380 L730 570 L900 440 L1080 590 L1200 510 L1200 800 L0 800 Z"
        fill="var(--secondary)"
        opacity="0.28"
      />
      <path
        d="M560 380 L620 444 L588 433 L560 458 L530 432 L496 446 Z"
        fill="var(--text-primary)"
        opacity="0.78"
      />
      <path
        d="M900 440 L946 493 L920 482 L900 502 L874 480 L850 494 Z"
        fill="var(--text-primary)"
        opacity="0.68"
      />
      <path
        d="M470 310 L514 357 L490 347 L470 365 L450 345 L432 358 Z"
        fill="var(--text-primary)"
        opacity="0.72"
      />
      <path
        d="M0 650 C230 590 380 630 560 615 C760 600 940 570 1200 620 L1200 800 L0 800 Z"
        fill="var(--accent)"
        opacity="0.28"
      />
      <rect x="0" y="660" width="1200" height="140" fill={`url(#${lake})`} />
      <g className="relax-motion relax-wave-slow">
        <path
          d="M40 700 C170 686 260 714 390 700 C520 686 610 714 740 700 C870 686 960 714 1090 700"
          fill="none"
          stroke="var(--text-primary)"
          strokeOpacity="0.16"
          strokeWidth="2"
        />
        <path
          d="M0 736 C150 722 250 748 400 734 C550 720 660 748 800 734 C950 720 1060 748 1200 734"
          fill="none"
          stroke="var(--text-primary)"
          strokeOpacity="0.12"
          strokeWidth="2"
        />
        <ellipse cx="260" cy="724" rx="76" ry="10" fill="var(--warn)" opacity="0.2" />
      </g>
      <path
        d="M0 760 C240 726 420 760 650 740 C860 722 1030 752 1200 736 L1200 800 L0 800 Z"
        fill="var(--surface-base)"
        opacity="0.86"
      />
    </svg>
  );
}

function OceanScene({ uid }: { uid: string }) {
  const sky = `relax-sky-${uid}`;
  const sea = `relax-sea-${uid}`;
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 1200 800"
      preserveAspectRatio="xMidYMid slice"
      className="h-full w-full"
    >
      <defs>
        <Gradient
          id={sky}
          stops={[
            { offset: "0%", color: "var(--surface-base)" },
            { offset: "54%", color: "var(--secondary)", opacity: 0.3 },
            { offset: "100%", color: "var(--warn)", opacity: 0.24 },
          ]}
        />
        <Gradient
          id={sea}
          stops={[
            { offset: "0%", color: "var(--secondary)", opacity: 0.42 },
            { offset: "55%", color: "var(--accent)", opacity: 0.3 },
            { offset: "100%", color: "var(--surface-base)", opacity: 0.95 },
          ]}
        />
      </defs>
      <rect width="1200" height="800" fill={`url(#${sky})`} />
      <circle cx="600" cy="315" r="96" fill="var(--warn)" opacity="0.42" />
      <circle cx="600" cy="315" r="176" fill="var(--warn)" opacity="0.08" />
      <g
        className="relax-motion relax-drift"
        stroke="var(--text-primary)"
        strokeOpacity="0.36"
        strokeWidth="3"
        strokeLinecap="round"
        fill="none"
      >
        <path d="M790 205 Q808 188 826 205 Q844 188 862 205" />
        <path d="M845 250 Q860 236 875 250 Q890 236 905 250" />
      </g>
      <rect x="0" y="425" width="1200" height="375" fill={`url(#${sea})`} />
      <rect x="0" y="425" width="1200" height="3" fill="var(--text-primary)" opacity="0.25" />
      <g opacity="0.32" fill="var(--warn)">
        <ellipse cx="600" cy="454" rx="105" ry="8" />
        <ellipse cx="600" cy="486" rx="72" ry="7" />
        <ellipse cx="600" cy="520" rx="52" ry="6" />
        <ellipse cx="600" cy="556" rx="36" ry="5" />
      </g>
      <g className="relax-motion relax-wave">
        <path
          d="M-80 500 C80 468 220 532 380 500 C540 468 680 532 840 500 C1000 468 1140 532 1300 500 L1300 560 L-80 560 Z"
          fill="var(--accent)"
          opacity="0.32"
        />
        <path
          d="M-80 560 C90 530 250 594 410 562 C570 530 710 594 870 562 C1030 530 1150 590 1300 562 L1300 630 L-80 630 Z"
          fill="var(--secondary)"
          opacity="0.26"
        />
      </g>
      <g className="relax-motion relax-wave-slow">
        <path
          d="M-100 646 C80 612 230 676 410 646 C590 616 730 678 910 648 C1070 620 1180 672 1320 648 L1320 730 L-100 730 Z"
          fill="var(--accent)"
          opacity="0.42"
        />
        <path
          d="M-100 726 C90 696 250 754 440 728 C630 702 780 756 960 730 C1100 710 1200 748 1320 730 L1320 810 L-100 810 Z"
          fill="var(--surface-base)"
          opacity="0.82"
        />
      </g>
      <g
        stroke="var(--text-primary)"
        strokeOpacity="0.28"
        strokeWidth="2"
        strokeLinecap="round"
        fill="none"
      >
        <path d="M140 474 Q174 464 208 474" />
        <path d="M880 462 Q920 450 960 462" />
        <path d="M300 608 Q340 596 380 608" />
        <path d="M760 640 Q804 628 848 640" />
      </g>
    </svg>
  );
}

function RainScene({ uid }: { uid: string }) {
  const sky = `relax-sky-${uid}`;
  const ground = `relax-ground-${uid}`;
  const drops = Array.from({ length: 46 }, (_, index) => {
    const x = (index * 47 + 23) % 1200;
    const y = (index * 83 + 17) % 800;
    const length = 34 + (index % 5) * 9;
    return { x, y, length };
  });
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 1200 800"
      preserveAspectRatio="xMidYMid slice"
      className="h-full w-full"
    >
      <defs>
        <Gradient
          id={sky}
          stops={[
            { offset: "0%", color: "var(--surface-base)" },
            { offset: "50%", color: "var(--tertiary)", opacity: 0.34 },
            { offset: "100%", color: "var(--secondary)", opacity: 0.24 },
          ]}
        />
        <Gradient
          id={ground}
          stops={[
            { offset: "0%", color: "var(--accent)", opacity: 0.34 },
            { offset: "100%", color: "var(--surface-base)", opacity: 0.96 },
          ]}
        />
      </defs>
      <rect width="1200" height="800" fill={`url(#${sky})`} />
      <g className="relax-motion relax-drift" fill="var(--tertiary)" opacity="0.38">
        <ellipse cx="260" cy="180" rx="220" ry="74" />
        <ellipse cx="460" cy="150" rx="180" ry="88" />
        <ellipse cx="680" cy="190" rx="210" ry="72" />
        <ellipse cx="920" cy="160" rx="240" ry="86" />
        <ellipse cx="1080" cy="214" rx="170" ry="62" />
      </g>
      <g
        className="relax-motion relax-rain"
        stroke="var(--text-primary)"
        strokeOpacity="0.26"
        strokeWidth="1.6"
        strokeLinecap="round"
      >
        {drops.map((drop, index) => (
          <line
            key={`rain-a-${index}`}
            x1={drop.x}
            y1={drop.y}
            x2={drop.x - 10}
            y2={drop.y + drop.length}
          />
        ))}
      </g>
      <g
        className="relax-motion relax-rain-slow"
        stroke="var(--secondary)"
        strokeOpacity="0.24"
        strokeWidth="1.4"
        strokeLinecap="round"
      >
        {drops
          .filter((_, index) => index % 2 === 0)
          .map((drop, index) => (
            <line
              key={`rain-b-${index}`}
              x1={drop.x + 26}
              y1={drop.y + 14}
              x2={drop.x + 16}
              y2={drop.y + 14 + drop.length * 0.8}
            />
          ))}
      </g>
      <path
        d="M0 640 C210 588 390 622 590 610 C790 598 960 570 1200 620 L1200 800 L0 800 Z"
        fill={`url(#${ground})`}
      />
      <g fill="none" stroke="var(--secondary)" strokeOpacity="0.42" strokeWidth="2">
        <ellipse cx="300" cy="704" rx="82" ry="15" />
        <ellipse cx="300" cy="704" rx="38" ry="7" />
        <ellipse cx="820" cy="682" rx="110" ry="20" />
        <ellipse cx="820" cy="682" rx="52" ry="9" />
        <ellipse cx="590" cy="750" rx="66" ry="12" />
      </g>
      <g fill="var(--accent)" opacity="0.5">
        <ellipse cx="120" cy="668" rx="22" ry="8" />
        <ellipse cx="1060" cy="706" rx="30" ry="10" />
      </g>
    </svg>
  );
}

function LakeScene({ uid }: { uid: string }) {
  const sky = `relax-sky-${uid}`;
  const water = `relax-water-${uid}`;
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 1200 800"
      preserveAspectRatio="xMidYMid slice"
      className="h-full w-full"
    >
      <defs>
        <Gradient
          id={sky}
          stops={[
            { offset: "0%", color: "var(--surface-base)" },
            { offset: "48%", color: "var(--tertiary)", opacity: 0.34 },
            { offset: "100%", color: "var(--accent)", opacity: 0.26 },
          ]}
        />
        <Gradient
          id={water}
          stops={[
            { offset: "0%", color: "var(--secondary)", opacity: 0.36 },
            { offset: "60%", color: "var(--accent)", opacity: 0.22 },
            { offset: "100%", color: "var(--surface-base)", opacity: 0.94 },
          ]}
        />
      </defs>
      <rect width="1200" height="800" fill={`url(#${sky})`} />
      <circle cx="850" cy="170" r="70" fill="var(--text-primary)" opacity="0.42" />
      <circle cx="850" cy="170" r="128" fill="var(--text-primary)" opacity="0.08" />
      <g fill="var(--text-primary)" opacity="0.5">
        {[
          [120, 110],
          [220, 190],
          [340, 90],
          [450, 160],
          [560, 100],
          [690, 220],
          [1040, 110],
          [1120, 230],
          [170, 280],
          [520, 260],
        ].map(([cx, cy], index) => (
          <circle
            key={`star-${index}`}
            cx={cx}
            cy={cy}
            r={index % 3 === 0 ? 2.4 : 1.6}
            className="relax-motion relax-twinkle"
          />
        ))}
      </g>
      <path
        d="M0 470 L150 360 L280 450 L420 310 L560 470 L700 350 L860 460 L990 370 L1200 480 L1200 560 L0 560 Z"
        fill="var(--tertiary)"
        opacity="0.36"
      />
      <path
        d="M0 515 C160 470 300 510 470 505 C660 498 780 458 960 492 C1060 510 1140 530 1200 540 L1200 800 L0 800 Z"
        fill="var(--accent)"
        opacity="0.24"
      />
      <rect x="0" y="525" width="1200" height="275" fill={`url(#${water})`} />
      <g className="relax-motion relax-wave-slow">
        <ellipse cx="850" cy="580" rx="90" ry="7" fill="var(--text-primary)" opacity="0.18" />
        <ellipse cx="850" cy="614" rx="64" ry="6" fill="var(--text-primary)" opacity="0.14" />
        <ellipse cx="850" cy="648" rx="42" ry="5" fill="var(--text-primary)" opacity="0.1" />
        <path
          d="M40 584 C190 570 290 596 440 582 C590 568 700 594 850 580 C1000 566 1090 592 1180 580"
          fill="none"
          stroke="var(--text-primary)"
          strokeOpacity="0.14"
          strokeWidth="2"
        />
      </g>
      <g className="relax-motion relax-sway">
        <path
          d="M120 780 C118 710 130 660 146 620"
          fill="none"
          stroke="var(--tertiary)"
          strokeWidth="4"
          strokeLinecap="round"
        />
        <path
          d="M160 780 C160 720 170 680 184 646"
          fill="none"
          stroke="var(--tertiary)"
          strokeWidth="3"
          strokeLinecap="round"
          opacity="0.8"
        />
        <ellipse cx="146" cy="620" rx="8" ry="22" fill="var(--accent)" opacity="0.7" />
        <ellipse cx="184" cy="646" rx="7" ry="18" fill="var(--accent)" opacity="0.55" />
      </g>
      <path
        d="M0 748 C240 716 430 748 650 730 C860 714 1030 742 1200 726 L1200 800 L0 800 Z"
        fill="var(--surface-base)"
        opacity="0.84"
      />
      <g fill="var(--surface-elevated)" opacity="0.8">
        <rect x="900" y="690" width="210" height="14" rx="4" />
        <rect x="938" y="704" width="12" height="46" />
        <rect x="1058" y="704" width="12" height="46" />
      </g>
    </svg>
  );
}

export function RelaxScene({ scene }: { scene: SceneId }) {
  const uid = useId().replace(/[^a-zA-Z0-9]/g, "");
  switch (scene) {
    case "forest":
      return <ForestScene uid={uid} />;
    case "mountain":
      return <MountainScene uid={uid} />;
    case "ocean":
      return <OceanScene uid={uid} />;
    case "rain":
      return <RainScene uid={uid} />;
    case "lake":
      return <LakeScene uid={uid} />;
  }
}
