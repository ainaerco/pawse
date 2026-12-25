/** Rotation at full deflection, radians (7°). */
const MAX_ANGLE = 0.122;
/** How far the back layer stands behind the front one, in sides of the card. */
const LAYER_DEPTH = 1.06;
/** Camera distance, in sides of the card. */
const CAMERA = 2.2;
const HOVER_ZOOM = 0.021;
/** How far the near corner may reach past the card's box, in half sides. */
const MAX_OVERHANG = 0.02;

const FOLLOW_TAU = 0.09;
const SETTLE_TAU = 0.16;
const DT_MAX = 0.05;
const EPS = 0.002;

/** How far the phone turns for full deflection, radians. */
const PHONE_RANGE = (18 * Math.PI) / 180;
/** How fast the way the phone is held becomes its new rest, seconds. */
const RECENTRE_TAU = 4;
/** After a pause this long the phone may have been picked up anew, seconds. */
const RECENTRE_GAP = 1;

/**
 * `x` and `y` are where the card looks, -1 to 1 from its centre, `y` downwards. `strength`
 * fades the zoom and the light; neither axis may exceed it, or a layer shows its edge.
 */
export type Pose = { x: number; y: number; strength: number };

export const REST: Pose = { x: 0, y: 0, strength: 0 };

export type Quaternion = { w: number; x: number; y: number; z: number };

const clamp = (value: number) => Math.min(1, Math.max(-1, value));

export function lookingAt(x: number, y: number): Pose {
  return { x: clamp(x), y: clamp(y), strength: 1 };
}

export function samePose(a: Pose, b: Pose): boolean {
  return a.x === b.x && a.y === b.y && a.strength === b.strength;
}

export function ease(pose: Pose, target: Pose, seconds: number): Pose {
  const tau = target.strength > 0 ? FOLLOW_TAU : SETTLE_TAU;
  const k = 1 - Math.exp(-Math.min(seconds, DT_MAX) / tau);
  const step = (from: number, to: number) => {
    const next = from + (to - from) * k;
    return Math.abs(to - next) < EPS ? to : next;
  };
  return {
    x: step(pose.x, target.x),
    y: step(pose.y, target.y),
    strength: step(pose.strength, target.strength),
  };
}

/** Where a pointer lies from the card's centre, reaching the ends at the window's edges. */
export function pointerAt(position: number, centre: number, end: number): number {
  const room = position < centre ? centre : end - centre;
  return clamp((position - centre) / Math.max(room, 1));
}

/** The card's own turn, for a square card of `side` CSS pixels. */
export function cardTransform(pose: Pose, side: number): string {
  const yaw = pose.x * MAX_ANGLE;
  const pitch = pose.y * MAX_ANGLE;
  const fit = (1 + MAX_OVERHANG) / reach(yaw, pitch);
  const zoom = Math.min(1 + HOVER_ZOOM * pose.strength, fit);
  return `scale(${zoom}) perspective(${CAMERA * side}px) rotateX(${-pitch}rad) rotateY(${yaw}rad)`;
}

/** How far the corners of a turned card reach, in half sides: 1 when flat. */
function reach(yaw: number, pitch: number): number {
  let furthest = 0;
  for (const u of [-0.5, 0.5]) {
    for (const v of [-0.5, 0.5]) {
      const towards = -Math.sin(yaw) * Math.cos(pitch) * u - Math.sin(pitch) * v;
      const scale = CAMERA / (CAMERA - towards);
      const x = Math.cos(yaw) * u * scale;
      const y = (Math.cos(pitch) * v - Math.sin(yaw) * Math.sin(pitch) * u) * scale;
      furthest = Math.max(furthest, Math.abs(x) * 2, Math.abs(y) * 2);
    }
  }
  return furthest;
}

export type Placement = { scale: number; x: number; y: number };

/**
 * How each layer lies on the card, front first: enlarged about the centre, then moved, in
 * sides of the card. The front one never moves; the others grow just enough that their
 * edges stay out of sight.
 */
export function placements(count: number, pose: Pose): Placement[] {
  const yaw = pose.x * MAX_ANGLE;
  const pitch = pose.y * MAX_ANGLE;
  const furthest = (Math.tan(MAX_ANGLE) / Math.cos(MAX_ANGLE)) * pose.strength;
  return Array.from({ length: count }, (_, i) => {
    const behind = (i / Math.max(count - 1, 1)) * LAYER_DEPTH;
    const scale = 1 / (1 - 2 * behind * furthest);
    return {
      scale,
      x: -behind * Math.tan(yaw) * scale,
      y: -behind * (Math.tan(pitch) / Math.cos(yaw)) * scale,
    };
  });
}

/** The attitude in a `deviceorientation` event, whose angles are in degrees. */
export function attitude(alpha: number, beta: number, gamma: number): Quaternion {
  const half = Math.PI / 360;
  const [sinX, cosX] = [Math.sin(beta * half), Math.cos(beta * half)];
  const [sinY, cosY] = [Math.sin(gamma * half), Math.cos(gamma * half)];
  const [sinZ, cosZ] = [Math.sin(alpha * half), Math.cos(alpha * half)];
  return {
    w: cosX * cosY * cosZ - sinX * sinY * sinZ,
    x: sinX * cosY * cosZ - cosX * sinY * sinZ,
    y: cosX * sinY * cosZ + sinX * cosY * sinZ,
    z: cosX * cosY * sinZ + sinX * sinY * cosZ,
  };
}

/** `q` or its negation, the same attitude, whichever is nearer to `to`. */
function nearest(q: Quaternion, to: Quaternion): Quaternion {
  const dot = q.w * to.w + q.x * to.x + q.y * to.y + q.z * to.z;
  return dot < 0 ? { w: -q.w, x: -q.x, y: -q.y, z: -q.z } : q;
}

/**
 * Turns the attitudes a phone reports into poses, measured from the way it is being held.
 * Whole rotations are compared, not angles: the browser's angles jump when a phone is
 * upright.
 */
export class PhoneTilt {
  #rest: Quaternion | null = null;
  #at = 0;

  /** `at` is in seconds, `screenAngle` is `screen.orientation.angle`. */
  pose(now: Quaternion, at: number, screenAngle: number): Pose {
    const elapsed = at - this.#at;
    this.#at = at;
    if (this.#rest === null || elapsed > RECENTRE_GAP) {
      this.#rest = now;
    } else {
      this.#rest = drift(this.#rest, now, 1 - Math.exp(-Math.max(elapsed, 0) / RECENTRE_TAU));
    }
    const { w, x, y, z } = this.#rest;
    const q = nearest(now, this.#rest);
    // The vector part of conj(rest) * now, doubled: the turn about the phone's own axes.
    const aboutX = 2 * (w * q.x - x * q.w - y * q.z + z * q.y);
    const aboutY = 2 * (w * q.y - y * q.w - z * q.x + x * q.z);
    const angle = (screenAngle * Math.PI) / 180;
    const aboutRight = aboutX * Math.cos(angle) - aboutY * Math.sin(angle);
    const aboutUp = aboutX * Math.sin(angle) + aboutY * Math.cos(angle);
    // The side that turns away from the viewer is the one a pointer would be over.
    return lookingAt(aboutUp / PHONE_RANGE, aboutRight / PHONE_RANGE);
  }
}

function drift(from: Quaternion, to: Quaternion, share: number): Quaternion {
  const near = nearest(to, from);
  const w = from.w + (near.w - from.w) * share;
  const x = from.x + (near.x - from.x) * share;
  const y = from.y + (near.y - from.y) * share;
  const z = from.z + (near.z - from.z) * share;
  const length = Math.hypot(w, x, y, z);
  return { w: w / length, x: x / length, y: y / length, z: z / length };
}
