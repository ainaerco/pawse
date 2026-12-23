<script lang="ts">
  import { Remote, type AlbumEntry, type HomePage, type ShelfKind } from "./connection.svelte";
  import HistoryBrowser from "./HistoryBrowser.svelte";
  import { LivePage } from "./listening/page.svelte";
  import SearchField from "./SearchField.svelte";

  let {
    remote,
    active,
    onalbum,
    inDetail = $bindable(false),
  }: {
    remote: Remote;
    active: boolean;
    onalbum: (album: AlbumEntry) => void;
    inDetail?: boolean;
  } = $props();

  const titles: Record<ShelfKind, string> = {
    recently_played: "Recently played",
    recently_added: "Recently added",
    most_played: "Most played",
    forgotten: "Forgotten favorites",
  };

  const page = new LivePage<HomePage>(
    () => remote,
    () => active && !inDetail,
    (query) => `/api/home?q=${query}`,
  );
  let listEl = $state<HTMLElement | null>(null);

  $effect(() => {
    page.shown;
    listEl?.scrollTo(0, 0);
  });

  export function goBack() {
    inDetail = false;
  }
</script>

{#if inDetail}
  <HistoryBrowser {remote} {active} />
{/if}
<div class={`min-h-0 flex-1 flex-col ${inDetail ? "hidden" : "flex"}`}>
  <div class="flex items-center gap-1 px-3 py-2">
    <SearchField bind:value={page.search} label="Search albums" />
    <button
      class="flex h-11 flex-shrink-0 items-center gap-1.5 rounded-full px-3 text-sm font-medium text-neutral-300 transition active:scale-95 hover:bg-white/10 hover:text-white lg:h-9 lg:text-xs"
      onclick={() => (inDetail = true)}
    >
      <svg class="h-5 w-5 lg:h-4 lg:w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M4 5v4h4" />
        <path d="M4.6 9A8 8 0 1 1 4 13" />
        <path d="M12 8v4.5l3 1.8" />
      </svg>
      History
    </button>
  </div>
  <div bind:this={listEl} class="min-h-0 flex-1 overflow-y-auto pb-[max(1rem,env(safe-area-inset-bottom))]">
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
      <p class="px-3 py-10 text-center text-sm text-neutral-500">
        Play some music and it will show up here.
      </p>
    {:else if page.data.shelves.length === 0}
      <p class="px-3 py-10 text-center text-sm text-neutral-500">No albums match your search.</p>
    {:else}
      {#key page.shown}
        {#each page.data.shelves as shelf (shelf.kind)}
          <section class="pb-3" aria-label={titles[shelf.kind]}>
            <h3 class="flex items-baseline gap-2 px-4 pb-1 pt-2 text-base font-semibold">
              {titles[shelf.kind]}
              {#if shelf.days !== null}
                <span class="text-xs font-normal text-neutral-500">Last {shelf.days} days</span>
              {/if}
            </h3>
            <div class="flex overflow-x-auto overscroll-x-contain px-2 [scrollbar-color:rgba(255,255,255,0.2)_transparent] [scrollbar-width:thin]">
              {#each shelf.albums as album (album.id)}
                <button
                  class="w-36 flex-shrink-0 rounded-xl p-2 text-left transition active:scale-[0.97] hover:bg-white/5 lg:w-32"
                  onclick={() => onalbum(album)}
                >
                  <div class="aspect-square w-full overflow-hidden rounded-lg bg-neutral-800">
                    {#if album.cover_id !== null}
                      <img src={`/api/cover?id=${album.cover_id}`} alt="" loading="lazy" class="h-full w-full object-cover" />
                    {:else}
                      <div class="flex h-full w-full items-center justify-center text-neutral-600">
                        <svg class="h-1/2 w-1/2" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                          <path stroke-linecap="round" stroke-linejoin="round" d="M9 18V5l12-2v13" />
                          <circle cx="6" cy="18" r="3" />
                          <circle cx="18" cy="16" r="3" />
                        </svg>
                      </div>
                    {/if}
                  </div>
                  <p class="mt-1.5 truncate text-sm text-neutral-200">{album.title || "No metadata"}</p>
                  <p class="truncate text-xs text-neutral-400">{album.artist}</p>
                </button>
              {/each}
            </div>
          </section>
        {/each}
      {/key}
    {/if}
  </div>
</div>
