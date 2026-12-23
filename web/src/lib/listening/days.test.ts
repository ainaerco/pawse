import assert from "node:assert/strict";
import { test } from "node:test";
import { dayLabel, dayStart, groupByDay } from "./days.ts";

// A zone far from UTC with daylight saving: its days differ from UTC's, and in 2026 the
// clocks went forward on March 8 (a 23 hour day).
process.env.TZ = "America/New_York";

const at = (iso: string) => Date.parse(iso) / 1000;
const play = (id: number, iso: string) => ({ id, started_at: at(iso) });

test("days are the browser's, not UTC's", () => {
  const days = groupByDay([
    play(1, "2026-03-06T04:30:00Z"),
    play(2, "2026-03-05T06:00:00Z"),
    play(3, "2026-03-05T04:59:59Z"),
  ]);
  assert.deepEqual(
    days.map((day) => day.plays.map(({ play }) => play.id)),
    [[1, 2], [3]],
  );
  assert.equal(days[0].start, Date.parse("2026-03-05T05:00:00Z"));
});

test("only the last two days are named", () => {
  const label = (day: string, now: string) =>
    dayLabel(dayStart(Date.parse(day)), dayStart(Date.parse(now)));
  assert.equal(label("2026-03-06T12:00:00Z", "2026-03-07T04:00:00Z"), "Today");
  assert.equal(label("2026-03-05T12:00:00Z", "2026-03-07T04:00:00Z"), "Yesterday");
  assert.equal(label("2026-03-04T12:00:00Z", "2026-03-07T04:00:00Z"), "March 4, 2026");
});

test("yesterday survives a day that is not 24 hours long", () => {
  const today = dayStart(Date.parse("2026-03-09T15:00:00Z"));
  assert.equal(dayLabel(dayStart(Date.parse("2026-03-08T15:00:00Z")), today), "Yesterday");
});

test("a track played twice in one second still gets its own key", () => {
  const [day] = groupByDay([play(1, "2026-03-05T12:00:00Z"), play(1, "2026-03-05T12:00:00Z")]);
  const keys = day.plays.map(({ key }) => key);
  assert.equal(new Set(keys).size, 2);
});
