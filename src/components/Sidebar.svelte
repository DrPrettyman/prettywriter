<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { sidebarVisible, documents, categories, selectedDocumentId, currentDocument, sidebarMode } from "$lib/stores";
  import { createDocument, listDocuments, listCategories, deleteDocument, getDocument } from "$lib/api";
  import DocumentList from "./DocumentList.svelte";
  import CategoryTree from "./CategoryTree.svelte";
  import TagList from "./TagList.svelte";

  async function handleNewDocument() {
    const doc = await createDocument();
    $documents = await listDocuments();
    $selectedDocumentId = doc.id;
    $currentDocument = doc;
  }

  async function handleDeleteDocument() {
    if (!$selectedDocumentId) return;
    await deleteDocument($selectedDocumentId);
    $selectedDocumentId = null;
    $currentDocument = null;
    $documents = await listDocuments();
  }

  async function refresh() {
    $documents = await listDocuments();
    $categories = await listCategories();
  }

  // Load doc when selection changes
  $effect(() => {
    const id = $selectedDocumentId;
    if (id !== null) {
      getDocument(id).then((doc) => {
        $currentDocument = doc;
      });
    }
  });

  // Initial data load
  $effect(() => {
    refresh();
  });

  // Listen for backend events (e.g. after file import)
  onMount(() => {
    const unlisten = listen("documents-changed", () => {
      refresh();
    });
    return () => { unlisten.then((f) => f()); };
  });
</script>

{#if $sidebarVisible}
  <aside class="sidebar">
    <div class="sidebar-header">
      <span class="app-title">PrettyWriter</span>
      <div class="header-actions">
        <button class="action-btn" onclick={handleNewDocument} title="New document">+</button>
        {#if $selectedDocumentId}
          <button class="action-btn delete" onclick={handleDeleteDocument} title="Delete document">🗑</button>
        {/if}
      </div>
    </div>

    <div class="mode-toggle">
      <button
        class="mode-btn"
        class:active={$sidebarMode === "recent"}
        onclick={() => ($sidebarMode = "recent")}
      >Recent</button>
      <button
        class="mode-btn"
        class:active={$sidebarMode === "category"}
        onclick={() => ($sidebarMode = "category")}
      >Category</button>
      <button
        class="mode-btn"
        class:active={$sidebarMode === "tags"}
        onclick={() => ($sidebarMode = "tags")}
      >Tags</button>
    </div>

    {#if $sidebarMode === "recent"}
      <DocumentList />
    {:else if $sidebarMode === "category"}
      <CategoryTree />
    {:else}
      <TagList />
    {/if}
  </aside>
{/if}

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    background: #222;
    border-right: 1px solid #333;
    width: 280px;
    min-width: 280px;
    overflow: hidden;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid #333;
  }

  .app-title {
    font-weight: bold;
    color: #d4d4d4;
    font-size: 0.95em;
  }

  .header-actions {
    display: flex;
    gap: 4px;
  }

  .action-btn {
    background: none;
    border: 1px solid #444;
    color: #888;
    cursor: pointer;
    padding: 2px 8px;
    font-family: inherit;
    font-size: 1em;
    border-radius: 3px;
  }

  .action-btn:hover {
    color: #d4d4d4;
    border-color: #666;
  }

  .action-btn.delete:hover {
    border-color: #aa5555;
  }

  .mode-toggle {
    display: flex;
    border-bottom: 1px solid #333;
    flex-shrink: 0;
  }

  .mode-btn {
    flex: 1;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    color: #666;
    cursor: pointer;
    font-family: inherit;
    font-size: 0.8em;
    padding: 8px 0;
    text-align: center;
  }

  .mode-btn:hover {
    color: #888;
  }

  .mode-btn.active {
    color: #d4d4d4;
    border-bottom-color: #55aa99;
  }
</style>
