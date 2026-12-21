import { useId } from "react";

interface SparklineProps {
  data: number[];
  width?: number;
  height?: number;
  ariaLabel?: string;
  className?: string;
  strokeVar?: string;
  filled?: boolean;
}

/**
 * Minimal SVG sparkline for real series only. Fewer than two points renders
 * nothing (never a flat invented line). Uses a vertical linear gradient fade
 * and an endpoint highlight dot for crisp modern telemetry readability.
 */
export function Sparkline({
  data,
  width = 220,
  height = 44,
  ariaLabel,
  className = "h-11 w-full",
  strokeVar = "var(--accent)",
  filled = false,
}: SparklineProps) {
  const uid = useId().replace(/:/g, "");
  if (data.length < 2) return null;

  const min = Math.min(...data);
  const max = Math.max(...data);
  const span = max - min;
  const padX = 4;
  const padY = 4;
  const usableHeight = height - padY * 2;
  const usableWidth = width - padX * 2;

  const coords = data.map((value, index) => {
    const x = padX + (index / (data.length - 1)) * usableWidth;
    const ratio = span > 0 ? (value - min) / span : 0.5;
    const y = padY + (1 - ratio) * usableHeight;
    return { x, y };
  });

  const points = coords
    .map(({ x, y }) => `${x.toFixed(1)},${y.toFixed(1)}`)
    .join(" ");

  const first = coords[0]!;
  const last = coords[coords.length - 1]!;
  const areaPoints = filled
    ? `${first.x.toFixed(1)},${(height - 1).toFixed(1)} ${points} ${last.x.toFixed(1)},${(height - 1).toFixed(1)}`
    : null;
  const gradId = `spark-fill-${uid}`;

  return (
    <svg
      viewBox={`0 0 ${width} ${height}`}
      preserveAspectRatio="none"
      className={className}
      role={ariaLabel ? "img" : undefined}
      aria-label={ariaLabel}
      aria-hidden={ariaLabel ? undefined : true}
    >
      {areaPoints ? (
        <>
          <defs>
            <linearGradient id={gradId} x1="0%" y1="0%" x2="0%" y2="100%">
              <stop offset="0%" stopColor={strokeVar} stopOpacity="0.28" />
              <stop offset="100%" stopColor={strokeVar} stopOpacity="0" />
            </linearGradient>
          </defs>
          <polygon fill={`url(#${gradId})`} points={areaPoints} />
        </>
      ) : null}
      <polyline
        fill="none"
        stroke={strokeVar}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
        points={points}
      />
      {filled ? (
        <circle
          cx={last.x.toFixed(1)}
          cy={last.y.toFixed(1)}
          r="2.2"
          fill={strokeVar}
        />
      ) : null}
    </svg>
  );
}
