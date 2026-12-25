import { test } from "node:test";
import assert from "node:assert/strict";
import {
  attitude,
  cardTransform,
  ease,
  lookingAt,
  PhoneTilt,
  placements,
  pointerAt,
  REST,
  type Pose,
} from "./tilt.ts";

function near(actual: number, expected: number, within = 0.02) {
  assert.ok(Math.abs(actual - expected) <= within, `${actual}, expected ${expected}`);
}

test("at rest every layer lies flat on the card", () => {
  for (const { scale, x, y } of placements(3, REST)) {
    assert.equal(scale, 1);
    near(x, 0, 0);
    near(y, 0, 0);
  }
  assert.match(cardTransform(REST, 400), /^scale\(1\) /);
});

test("the front layer stays put and the ones behind slide further and grow more", () => {
  const [front, middle, back] = placements(3, lookingAt(1, 0));
  assert.equal(front.scale, 1);
  near(front.x, 0, 0);
  assert.ok(middle.x < 0 && back.x < middle.x);
  assert.ok(middle.scale > 1 && back.scale > middle.scale);
  near(back.scale, 1.36);
});

test("no layer shows its edge at any pose", () => {
  const poses: Pose[] = [
    lookingAt(1, 1),
    lookingAt(-1, 1),
    lookingAt(0, -1),
    { x: 0.5, y: -0.5, strength: 0.5 },
    { x: 0.1, y: 0.1, strength: 0.1 },
  ];
  for (const pose of poses) {
    for (const { scale, x, y } of placements(4, pose)) {
      assert.ok(scale / 2 - Math.abs(x) >= 0.4999, JSON.stringify(pose));
      assert.ok(scale / 2 - Math.abs(y) >= 0.4999, JSON.stringify(pose));
    }
  }
});

test("the pose eases to its target, never past its strength, and stops there", () => {
  const target = lookingAt(1, -1);
  let pose = REST;
  for (let i = 0; i < 200; i++) {
    pose = ease(pose, target, 1 / 60);
    assert.ok(Math.abs(pose.x) <= pose.strength && Math.abs(pose.y) <= pose.strength);
  }
  assert.deepEqual(pose, target);
});

test("a pointer reaches the ends at the edges of the window", () => {
  assert.equal(pointerAt(300, 300, 1000), 0);
  assert.equal(pointerAt(0, 300, 1000), -1);
  assert.equal(pointerAt(1000, 300, 1000), 1);
  assert.equal(pointerAt(650, 300, 1000), 0.5);
});

/** The pose after a phone held at the first angles moves to the second ones at once. */
function moved(from: number[], to: number[], screenAngle = 0): Pose {
  const phone = new PhoneTilt();
  phone.pose(attitude(from[0], from[1], from[2]), 10, screenAngle);
  return phone.pose(attitude(to[0], to[1], to[2]), 10.001, screenAngle);
}

test("a phone at rest looks straight, however it is held", () => {
  for (const held of [
    [0, 0, 0],
    [120, 45, 10],
    [300, 90, -30],
  ]) {
    const pose = moved(held, held);
    near(pose.x, 0);
    near(pose.y, 0);
  }
});

test("the edge turned away from the viewer is the one the card looks at", () => {
  // Flat on a table: gamma lowers the right edge, beta raises the top one.
  near(moved([0, 0, 0], [0, 0, 9]).x, 0.5);
  near(moved([0, 0, 0], [0, 9, 0]).y, 0.5);
  near(moved([0, 0, 0], [0, 0, -9]).x, -0.5);
});

test("an upright phone answers a turn about its long side without a jump", () => {
  // Upright, that turn is alpha's; the same attitude can be told as gamma flipping over.
  const pose = moved([0, 90, 0], [9, 90, 0]);
  near(pose.x, 0.5);
  near(pose.y, 0);
  const past = moved([0, 89, 0], [180, 89, 180]);
  near(past.x, 0);
  near(past.y, 2 / 18, 0.03);
});

test("the axes follow the screen when the phone lies on its side", () => {
  const turned = moved([0, 0, 0], [0, 9, 0], 90);
  near(turned.x, 0.5);
  near(turned.y, 0);
  near(moved([0, 0, 0], [0, 0, 9], 90).y, -0.5);
  near(moved([0, 0, 0], [0, 9, 0], 270).x, -0.5);
});

test("a new way of holding the phone becomes its rest", () => {
  const phone = new PhoneTilt();
  phone.pose(attitude(0, 40, 0), 0, 0);
  const held = attitude(0, 55, 0);
  const first = phone.pose(held, 0.02, 0).y;
  let last = first;
  for (let at = 0.04; at < 20; at += 0.02) last = phone.pose(held, at, 0).y;
  assert.ok(first > 0.7);
  near(last, 0);

  phone.pose(attitude(0, 40, 0), 30, 0);
  near(phone.pose(attitude(0, 40, 0), 30.02, 0).y, 0);
});
