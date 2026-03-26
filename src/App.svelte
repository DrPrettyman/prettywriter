<script lang="ts">
  import Sidebar from "./components/Sidebar.svelte";
  import MetadataPanel from "./components/MetadataPanel.svelte";
  import Editor from "./components/Editor.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import {
    sidebarVisible,
    selectedDocumentId,
    currentDocument,
    editorFontSize,
  } from "$lib/stores";

  function toggleSidebar() {
    $sidebarVisible = !$sidebarVisible;
  }

  function handleKeydown(e: KeyboardEvent) {
    // Cmd+B toggles sidebar
    if (e.metaKey && e.key === "b") {
      e.preventDefault();
      toggleSidebar();
    }
    // Cmd+= / Cmd++ zoom in
    if (e.metaKey && (e.key === "=" || e.key === "+")) {
      e.preventDefault();
      $editorFontSize = Math.min($editorFontSize + 2, 40);
    }
    // Cmd+- zoom out
    if (e.metaKey && e.key === "-") {
      e.preventDefault();
      $editorFontSize = Math.max($editorFontSize - 2, 10);
    }
    // Escape deselects current document
    if (e.key === "Escape" && $selectedDocumentId) {
      $selectedDocumentId = null;
      $currentDocument = null;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="app-layout">
  <Sidebar />
  <main class="main-area">
    {#if $currentDocument}
      <MetadataPanel />
      <Editor />
    {:else}
      <div class="welcome">
        <p>Select a document or create a new one.</p>
        <p class="hint">⌘B to toggle sidebar</p>
      </div>
    {/if}
    <StatusBar />
  </main>
</div>

<style>
  .app-layout {
    display: flex;
    flex-direction: row;
    height: 100%;
    width: 100%;
  }

  .main-area {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
  }

  .welcome {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: #666;
  }

  .hint {
    font-size: 0.85em;
    color: #555;
  }
</style>
