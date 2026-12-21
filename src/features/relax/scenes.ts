export type SceneId = "forest" | "mountain" | "ocean" | "rain" | "lake";

export const SCENES: ReadonlyArray<{
  id: SceneId;
  label: string;
  description: string;
}> = [
  { id: "forest", label: "Forest", description: "Layered pines and soft mist" },
  { id: "mountain", label: "Mountain", description: "Quiet alpine ridges" },
  { id: "ocean", label: "Ocean", description: "Slow rolling surf" },
  { id: "rain", label: "Rain", description: "Cloud cover and falling lines" },
  { id: "lake", label: "Lake", description: "Still water at dusk" },
];
