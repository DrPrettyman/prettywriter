<script lang="ts">
  import { documents } from "$lib/stores";
  import DocumentCard from "./DocumentCard.svelte";
</script>

<div class="document-list">
  {#each $documents as doc (doc.id)}
    <DocumentCard {doc} />
  {:else}
    <div class="empty">No documents yet.</div>
  {/each}
</div>

<style>
  .document-list {
    overflow-y: auto;
    flex: 1;
  }

  .empty {
    padding: 24px 16px;
    color: #666;
    text-align: center;
    font-style: italic;
  }
</style>
