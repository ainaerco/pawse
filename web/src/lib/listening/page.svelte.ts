import { untrack } from "svelte";
import type { Remote } from "../connection.svelte";

const TYPING_PAUSE_MS = 200;

/** A searchable page kept fresh: it loads while `wanted`, and again when plays, likes, the
 * catalog, the search or the connection change. */
export class LivePage<T> {
  data = $state.raw<T | null>(null);
  /** There is nothing to show for the search. A failed refresh keeps the page it had. */
  error = $state(false);
  /** The search `data` answers; `search` runs ahead of it while typing. */
  shown = $state("");

  #search = $state("");
  #query = $state("");
  #retries = $state(0);
  #key = "";
  #seq = 0;
  #typing: ReturnType<typeof setTimeout> | null = null;

  constructor(source: () => Remote, wanted: () => boolean, url: (query: string) => string) {
    $effect(() => {
      const remote = source();
      const connection = remote.connection;
      if (connection === 0 || !wanted()) return;
      const query = this.#query;
      const target = url(encodeURIComponent(query));
      const key = [connection, remote.libraryRev, remote.historyRev, this.#retries, target].join();
      untrack(() => this.#load(target, query, key));
    });
  }

  get search(): string {
    return this.#search;
  }

  set search(value: string) {
    this.#search = value;
    if (this.#typing !== null) clearTimeout(this.#typing);
    const apply = () => (this.#query = value.trim());
    if (value === "") apply();
    else this.#typing = setTimeout(apply, TYPING_PAUSE_MS);
  }

  retry() {
    this.#retries += 1;
  }

  async #load(target: string, query: string, key: string) {
    if (key === this.#key) return;
    this.#key = key;
    const seq = ++this.#seq;
    try {
      const reply = await fetch(target);
      if (!reply.ok) throw new Error();
      const data: T = await reply.json();
      if (seq !== this.#seq) return;
      this.shown = query;
      this.data = data;
      this.error = false;
    } catch {
      if (seq !== this.#seq) return;
      this.#key = "";
      this.error = this.data === null || query !== this.shown;
    }
  }
}
