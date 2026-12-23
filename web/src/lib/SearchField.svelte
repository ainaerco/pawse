<script lang="ts">
  let { value = $bindable(""), label }: { value?: string; label: string } = $props();
</script>

<div class="relative min-w-0 flex-1">
  <svg class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-neutral-500" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
    <circle cx="11" cy="11" r="6.5" />
    <path d="M16 16l4.5 4.5" />
  </svg>
  <!-- Under 16px iOS zooms the page in on focus. -->
  <input
    type="text"
    inputmode="search"
    enterkeyhint="search"
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
    class="h-11 w-full rounded-full bg-white/5 pl-9 pr-11 text-base text-white outline-none transition placeholder:text-neutral-500 focus:bg-white/10 focus-visible:ring-1 focus-visible:ring-white/30 lg:h-9 lg:text-sm"
    placeholder={label}
    aria-label={label}
    bind:value
    onkeydown={(e) => {
      if (e.key === "Enter") e.currentTarget.blur();
      else if (e.key === "Escape") value = "";
    }}
  />
  {#if value !== ""}
    <button
      class="absolute right-0 top-0 flex h-11 w-11 items-center justify-center text-neutral-400 transition active:scale-90 hover:text-white lg:h-9 lg:w-9"
      aria-label="Clear search"
      onclick={() => (value = "")}
    >
      <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
        <path d="M6 6l12 12M18 6L6 18" />
      </svg>
    </button>
  {/if}
</div>
