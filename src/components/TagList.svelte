<script lang="ts">
  import { documents, selectedDocumentId } from "$lib/stores";

  let expandedTags = $state<Set<string>>(new Set());

  // Build a map of tag → docs, sorted alphabetically by tag
  let tagGroups = $derived(() => {
    const map = new Map<string, typeof $documents>();
    for (const doc of $documents) {
      for (const tag of doc.tags) {
        if (!map.has(tag)) map.set(tag, []);
        map.get(tag)!.push(doc);
      }
    }
    const untagged = $documents.filter((d) => d.tags.length === 0);
    return { tags: [...map.entries()].sort((a, b) => a[0].localeCompare(b[0])), untagged };
  });

  function toggleTag(tag: string) {
    const next = new Set(expandedTags);
    if (next.has(tag)) next.delete(tag);
    else next.add(tag);
    expandedTags = next;
  }

  function selectDoc(id: number) {
    $selectedDocumentId = id;
  }
</script>

<div class="tag-list">
  {#each tagGroups().tags as [tag, docs] (tag)}
    <div class="tag-group">
      <button class="tag-header" onclick={() => toggleTag(tag)}>
        <span class="toggle">{expandedTags.has(tag) ? "▾" : "▸"}</span>
        <span class="tag-name">{tag}</span>
        <span class="tag-count">{docs.length}</span>
      </button>
      {#if expandedTags.has(tag)}
        <div class="tag-docs">
          {#each docs as doc (doc.id)}
            <button
              class="doc-item"
              class:selected={$selectedDocumentId === doc.id}
              onclick={() => selectDoc(doc.id)}
            >{doc.title}</button>
          {/each}
        </div>
      {/if}
    </div>
  {:else}
    {#if tagGroups().untagged.length === 0}
      <div class="empty">No documents yet.</div>
    {/if}
  {/each}

  {#if tagGroups().untagged.length > 0}
    <div class="tag-group untagged-group">
      <span class="untagged-label">Untagged</span>
      {#each tagGroups().untagged as doc (doc.id)}
        <button
          class="doc-item"
          class:selected={$selectedDocumentId === doc.id}
          onclick={() => selectDoc(doc.id)}
        >{doc.title}</button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .tag-list {
    overflow-y: auto;
    flex: 1;
    padding: 4px 0;
  }

  .tag-group {
    padding-left: 8px;
  }

  .tag-header {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    background: none;
    border: none;
    color: #d4d4d4;
    font-family: inherit;
    font-size: 0.9em;
    padding: 4px 8px;
    text-align: left;
    cursor: pointer;
  }

  .tag-header:hover {
    background: #2a2a2a;
  }

  .toggle {
    color: #888;
    width: 16px;
    font-size: 0.85em;
  }

  .tag-name {
    flex: 1;
  }

  .tag-count {
    color: #666;
    font-size: 0.8em;
  }

  .tag-docs {
    padding-left: 12px;
  }

  .doc-item {
    display: block;
    width: 100%;
    background: none;
    border: none;
    color: #888;
    font-family: inherit;
    font-size: 0.85em;
    padding: 3px 4px 3px 20px;
    text-align: left;
    cursor: pointer;
  }

  .doc-item:hover {
    color: #d4d4d4;
  }

  .doc-item.selected {
    color: #55aa99;
  }

  .untagged-group {
    border-top: 1px solid #333;
    margin-top: 4px;
    padding-top: 8px;
  }

  .untagged-label {
    display: block;
    font-size: 0.8em;
    color: #666;
    padding: 0 8px 4px;
    font-style: italic;
  }

  .empty {
    padding: 8px 16px;
    color: #666;
    font-size: 0.85em;
    font-style: italic;
  }
</style>
