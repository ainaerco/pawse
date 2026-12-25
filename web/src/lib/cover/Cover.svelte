<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import type { Remote } from "../connection.svelte";
  import { CoverMotion } from "./motion.svelte";
  import { cardTransform, placements } from "./tilt";

  let { remote }: { remote: Remote } = $props();

  const stillness = new MediaQuery("(prefers-reduced-motion: reduce)");
  const motion = new CoverMotion();

  let card = $state<HTMLElement | null>(null);
  let side = $state(0);
  /** The layers of the cover shown, front first; empty for a plain one. */
  let layers = $state.raw<string[]>([]);

  const placed = $derived(placements(layers.length, motion.pose));

  async function fetchLayers(id: number, signal: AbortSignal): Promise<string[]> {
    const response = await fetch(`/api/cover/layers?id=${id}`, { signal });
    if (!response.ok) return [];
    const found: string[] = await response.json();
    // Decoded before they are shown, or the cover would blink.
    await Promise.all(
      found.map((src) => {
        const image = new Image();
        image.src = src;
        return image.decode();
      }),
    );
    return found;
  }

  $effect(() => {
    const id = remote.coverId;
    layers = [];
    if (id === null || stillness.current) return;
    const asking = new AbortController();
    fetchLayers(id, asking.signal)
      .then((found) => {
        if (!asking.signal.aborted) layers = found;
      })
      .catch(() => {});
    return () => asking.abort();
  });

  $effect(() => {
    if (card !== null && layers.length > 0) return motion.follow(card);
  });
</script>

<div
  bind:this={card}
  class="aspect-square w-full lg:w-80 lg:flex-shrink-0 xl:w-96 2xl:w-[26rem]"
  class:touch-pan-y={layers.length > 0}
>
  <div
    bind:clientWidth={side}
    class="relative isolate h-full w-full overflow-hidden rounded-3xl bg-neutral-800/60 shadow-2xl ring-1 ring-white/10"
    style:transform={layers.length > 0 ? cardTransform(motion.pose, side) : undefined}
  >
    {#if layers.length > 0}
      {#each layers as src, i (i)}
        <img
          {src}
          alt=""
          draggable="false"
          class="pointer-events-none absolute inset-0 h-full w-full select-none object-cover"
          style:z-index={layers.length - i}
          style:transform={`translate(${placed[i].x * 100}%, ${placed[i].y * 100}%) scale(${placed[i].scale})`}
        />
      {/each}
      <div
        class="glare pointer-events-none absolute inset-0"
        style:z-index={layers.length + 1}
        style:opacity={motion.pose.strength}
        style:--x={`${50 + motion.pose.x * 50}%`}
        style:--y={`${50 + motion.pose.y * 50}%`}
        style:--reach={`${side * 0.85}px`}
      ></div>
      {#if motion.canAsk}
        <button
          class="absolute inset-0 flex items-end justify-center pb-4"
          style:z-index={layers.length + 2}
          onclick={() => motion.askForMotion()}
        >
          <span class="rounded-full bg-black/50 px-3 py-1.5 text-xs text-white backdrop-blur">
            Tap, then tilt your phone
          </span>
        </button>
      {/if}
    {:else if remote.coverUrl}
      {#key remote.coverUrl}
        <img
          src={remote.coverUrl}
          alt=""
          class="h-full w-full bg-cover bg-center object-cover"
          style:background-image={`url("${remote.coverThumbUrl}")`}
        />
      {/key}
    {:else}
      <div class="flex h-full w-full items-center justify-center text-neutral-600">
        <svg class="h-1/3 w-1/3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
          <path stroke-linecap="round" stroke-linejoin="round" d="M9 18V5l12-2v13" />
          <circle cx="6" cy="18" r="3" />
          <circle cx="18" cy="16" r="3" />
        </svg>
      </div>
    {/if}
  </div>
</div>

<style>
  .glare {
    background: radial-gradient(
      circle var(--reach) at var(--x) var(--y),
      rgb(255 255 255 / 0.1),
      rgb(255 255 255 / 0.088) 25%,
      rgb(255 255 255 / 0.056) 50%,
      rgb(255 255 255 / 0.019) 75%,
      transparent
    );
  }
</style>
