export type Day<T> = { start: number; plays: { key: string; play: T }[] };

/** Midnight in the browser's time zone, in ms. */
export function dayStart(ms: number): number {
  return new Date(ms).setHours(0, 0, 0, 0);
}

/** `plays` come newest first and stay in that order. */
export function groupByDay<T extends { id: number; started_at: number }>(plays: T[]): Day<T>[] {
  const days: Day<T>[] = [];
  const seen = new Map<string, number>();
  for (const play of plays) {
    const start = dayStart(play.started_at * 1000);
    if (days.at(-1)?.start !== start) days.push({ start, plays: [] });
    const name = `${play.started_at}:${play.id}`;
    const repeat = seen.get(name) ?? 0;
    seen.set(name, repeat + 1);
    days.at(-1)!.plays.push({ key: `${name}:${repeat}`, play });
  }
  return days;
}

export function dayLabel(start: number, today: number): string {
  if (start === today) return "Today";
  const yesterday = new Date(today);
  yesterday.setDate(yesterday.getDate() - 1);
  if (start === yesterday.getTime()) return "Yesterday";
  return new Date(start).toLocaleDateString("en-US", {
    month: "long",
    day: "numeric",
    year: "numeric",
  });
}
