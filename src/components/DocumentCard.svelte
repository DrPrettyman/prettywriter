<script lang="ts">
  import type { DocumentSummary } from "$lib/types";
  import { formatDate } from "$lib/utils";
  import { selectedDocumentId } from "$lib/stores";

  let { doc }: { doc: DocumentSummary } = $props();

  let isSelected = $derived($selectedDocumentId === doc.id);

  function select() {
    $selectedDocumentId = doc.id;
  }
</script>

<button
  class="document-card"
  class:selected={isSelected}
  onclick={select}
>
  <div class="card-title">{doc.title}</div>
  <div class="card-date">{formatDate(doc.updated_at)}</div>
  {#if doc.preview}
    <div class="card-preview">{doc.preview}</div>
  {/if}
  {#if doc.tags.length > 0}
    <div class="card-tags">
      {#each doc.tags as tag}
        <span class="tag">{tag}</span>
      {/each}
    </div>
  {/if}
</button>

<style>
  .document-card {
    display: block;
    width: 100%;
    padding: 12px 16px;
    border: none;
    border-bottom: 1px solid #333;
    background: transparent;
    color: #d4d4d4;
    text-align: left;
    cursor: pointer;
    font-family: inherit;
    font-size: inherit;
  }

  .document-card:hover {
    background: #2a2a2a;
  }

  .document-card.selected {
    background: #2a2a2a;
    border-left: 2px solid #55aa99;
  }

  .card-title {
    font-weight: bold;
    margin-bottom: 4px;
  }

  .card-date {
    font-size: 0.8em;
    color: #888;
    margin-bottom: 4px;
  }

  .card-preview {
    font-size: 0.85em;
    color: #666;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    margin-bottom: 4px;
  }

  .card-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .tag {
    font-size: 0.75em;
    padding: 1px 6px;
    border: 1px solid #444;
    border-radius: 3px;
    color: #888;
  }
</style>
