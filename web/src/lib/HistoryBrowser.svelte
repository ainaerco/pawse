<script lang="ts">
  import { tick, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { Remote, type HistoryPage, type HistoryPlay } from "./connection.svelte";
  import { dayLabel, dayStart, groupByDay } from "./listening/days";
  import { LivePage } from "./listening/page.svelte";
  import SearchField from "./SearchField.svelte";
  import TrackRow from "./TrackRow.svelte";

  const FIRST_PAGE = 200;

  let { remote, active }: { remote: Remote; active: boolean } = $props();

  let limit = $state(FIRST_PAGE);
  let today = $state(dayStart(Date.now()));
  let listEl = $state<HTMLElement | null>(null);
  let toast = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let shown = "";

  const page = new LivePage<HistoryPage>(
    () => remote,
    () => active,
    (query) => `/api/history?q=${query}&limit=${limit}`,
  );
  const days = $derived(groupByDay(page.data?.plays ?? []));

  $effect(() => {
    const check = () => (today = dayStart(Date.now()));
    const timer = setInterval(check, 30_000);
    document.addEventListener("visibilitychange", check);
    return () => {
      clearInterval(timer);
      document.removeEventListener("visibilitychange", check);
    };
  });

  // A play saved while the list is scrolled lands above the rows in view. Safari does not
  // anchor the scroll itself, so the first row in view is put back where it was.
  $effect.pre(() => {
    page.data;
    untrack(() => {
      const list = listEl;
      if (list === null) return;
      if (page.shown !== shown) {
        shown = page.shown;
        list.scrollTo(0, 0);
        return;
      }
      if (list.scrollTop === 0) return;
      const top = list.getBoundingClientRect().top;
      const row = [...list.querySelectorAll<HTMLElement>("[data-play]")].find(
        (el) => el.getBoundingClientRect().bottom > top,
      );
      const before = row?.getBoundingClientRect().top;
      tick().then(() => {
        if (row?.isConnected && before !== undefined) {
          list.scrollTop += row.getBoundingClientRect().top - before;
        }
      });
    });
  });

  function queueTrack(play: HistoryPlay) {
    remote.queueHistoryTrack(play.id);
    toast = `Queued: ${play.title}`;
    if (toastTimer !== null) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
      toastTimer = null;
    }, 1800);
  }
</script>

<div class="relative flex min-h-0 flex-1 flex-col">
  <div class="flex px-3 py-2">
    <SearchField bind:value={page.search} label="Search history" />
  </div>
  <div
    bind:this={listEl}
    class="min-h-0 flex-1 overflow-y-auto px-2 pb-[max(1rem,env(safe-area-inset-bottom))] [overflow-anchor:none]"
  >
    {#if page.error}
      <div class="flex flex-col items-center gap-3 px-3 py-10">
        <p class="text-center text-sm text-neutral-500">Failed to load. Check the connection.</p>
        <button
          class="rounded-full bg-white/10 px-4 py-1.5 text-sm text-neutral-200 transition active:scale-95 hover:bg-white/20"
          onclick={() => page.retry()}
        >
          Retry
        </button>
      </div>
    {:else if page.data === null}
      <p class="px-3 py-10 text-center text-sm text-neutral-500">Loading…</p>
    {:else if page.data.empty}
      <p class="px-3 py-10 text-center text-sm text-neutral-500">Tracks you play will show up here.</p>
    {:else if page.data.plays.length === 0}
      <p class="px-3 py-10 text-center text-sm text-neutral-500">No tracks match your search.</p>
    {:else}
      {#each days as day (day.start)}
        <section>
          <h3 class="px-3 pb-1 pt-4 text-sm font-semibold text-neutral-300">{dayLabel(day.start, today)}</h3>
          {#each day.plays as { key, play } (key)}
            <div data-play>
              <TrackRow
                {remote}
                track={play}
                unavailable={!play.available}
                onplay={() => remote.playHistoryTrack(play.id, play.started_at)}
                onqueue={() => queueTrack(play)}
              />
            </div>
          {/each}
        </section>
      {/each}
      {#if page.data.more}
        <div class="flex justify-center py-4">
          <button
            class="h-11 rounded-full bg-white/10 px-6 text-sm text-neutral-200 transition active:scale-95 hover:bg-white/20"
            onclick={() => (limit *= 2)}
          >
            Show more
          </button>
        </div>
      {/if}
    {/if}
  </div>

  {#if toast}
    <div
      class="pointer-events-none absolute inset-x-0 bottom-3 z-50 flex justify-center px-3"
      transition:fade={{ duration: 150 }}
    >
      <span class="max-w-full truncate rounded-full bg-emerald-400 px-4 py-2 text-sm font-medium text-neutral-950 shadow-lg">
        {toast}
      </span>
    </div>
  {/if}
</div>
