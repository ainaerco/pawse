import {
  attitude,
  ease,
  lookingAt,
  PhoneTilt,
  pointerAt,
  REST,
  samePose,
  type Pose,
} from "./tilt";

/** Safari sends no events until asked from a tap. Chrome has the method too, but needs none. */
type AskingEvent = { requestPermission?: () => Promise<"granted" | "denied"> };

const askingEvent = (globalThis as { DeviceOrientationEvent?: AskingEvent }).DeviceOrientationEvent;
const touchScreen = matchMedia("(pointer: coarse)");

/** How long a phone may stay silent before the tap is offered. */
const SILENCE_MS = 1000;

/** Safari's answer holds until the page is closed. */
let permission = $state<"unasked" | "granted" | "denied">(
  askingEvent?.requestPermission ? "unasked" : "granted",
);

/** Eases the pose of a layered cover after the phone, a finger or the mouse. */
export class CoverMotion {
  pose = $state.raw<Pose>(REST);
  #silent = $state(false);
  /** Whether a tap is needed before the phone's motion can be read. */
  canAsk = $derived(
    this.#silent && permission === "unasked" && isSecureContext && touchScreen.matches,
  );

  #target: Pose = REST;
  #phonePose: Pose | null = null;
  #phone = new PhoneTilt();
  #drag: { id: number; x: number; y: number } | null = null;
  #frame: number | null = null;
  #steppedAt = 0;

  /** Must be called from a tap. */
  async askForMotion() {
    try {
      permission = (await askingEvent?.requestPermission?.()) ?? "denied";
    } catch {
      permission = "denied";
    }
  }

  /** Follows input over `card` until the returned function is called. */
  follow(card: HTMLElement): () => void {
    const listening = new AbortController();
    const { signal } = listening;

    addEventListener(
      "pointermove",
      (e) => {
        if (this.#drag?.id === e.pointerId) {
          const { width, height } = card.getBoundingClientRect();
          const x = ((e.clientX - this.#drag.x) / width) * 2;
          const y = ((e.clientY - this.#drag.y) / height) * 2;
          this.#moveTo(lookingAt(x, y));
        } else if (e.pointerType === "mouse") {
          const box = card.getBoundingClientRect();
          this.#moveTo(
            lookingAt(
              pointerAt(e.clientX, box.left + box.width / 2, innerWidth),
              pointerAt(e.clientY, box.top + box.height / 2, innerHeight),
            ),
          );
        }
      },
      { signal },
    );
    document.documentElement.addEventListener(
      "pointerleave",
      (e) => {
        if (e.pointerType === "mouse") this.#moveTo(REST);
      },
      { signal },
    );
    card.addEventListener(
      "pointerdown",
      (e) => {
        if (e.pointerType !== "mouse" && this.#drag === null) {
          this.#drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
        }
      },
      { signal },
    );
    const release = (e: PointerEvent) => {
      if (this.#drag?.id !== e.pointerId) return;
      this.#drag = null;
      this.#moveTo(this.#phonePose ?? REST);
    };
    addEventListener("pointerup", release, { signal });
    addEventListener("pointercancel", release, { signal });

    if (touchScreen.matches) {
      addEventListener(
        "deviceorientation",
        (e) => {
          if (e.beta === null || e.gamma === null) return;
          permission = "granted";
          this.#phonePose = this.#phone.pose(
            attitude(e.alpha ?? 0, e.beta, e.gamma),
            performance.now() / 1000,
            screen.orientation?.angle ?? 0,
          );
          if (this.#drag === null) this.#moveTo(this.#phonePose);
        },
        { signal },
      );
    }

    const silence = setTimeout(() => (this.#silent = true), SILENCE_MS);

    return () => {
      listening.abort();
      clearTimeout(silence);
      this.#silent = false;
      if (this.#frame !== null) cancelAnimationFrame(this.#frame);
      this.#frame = null;
      this.#drag = null;
      this.#phonePose = null;
      this.#target = REST;
      this.pose = REST;
    };
  }

  #moveTo(target: Pose) {
    this.#target = target;
    if (this.#frame !== null || samePose(this.pose, target)) return;
    this.#steppedAt = performance.now();
    this.#frame = requestAnimationFrame(this.#step);
  }

  #step = (now: number) => {
    this.pose = ease(this.pose, this.#target, Math.max(now - this.#steppedAt, 0) / 1000);
    this.#steppedAt = now;
    this.#frame = samePose(this.pose, this.#target) ? null : requestAnimationFrame(this.#step);
  };
}
