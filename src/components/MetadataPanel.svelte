<script lang="ts">
  import {
    currentDocument,
    categories as categoriesStore,
    documents,
  } from "$lib/stores";
  import {
    updateDocument,
    ensureCategoryPath,
    listDocuments,
    listCategories,
  } from "$lib/api";
  import { buildCategoryPath } from "$lib/stores";
  import TagInput from "./TagInput.svelte";

  let title = $state("");
  let tags = $state<string[]>([]);
  let categoryPathInput = $state("");
  let editingCategory = $state(false);

  let allCategories = $derived($categoriesStore);
  let categoryLabel = $derived(
    $currentDocument?.category_id
      ? buildCategoryPath($currentDocument.category_id, allCategories)
      : "",
  );

  $effect(() => {
    if ($currentDocument) {
      title = $currentDocument.title;
      tags = [...$currentDocument.tags];
      editingCategory = false;
      categoryPathInput = "";
    }
  });

  async function saveTitle() {
    if (!$currentDocument) return;
    await updateDocument($currentDocument.id, { title });
    $documents = await listDocuments();
  }

  async function saveTags() {
    if (!$currentDocument) return;
    await updateDocument($currentDocument.id, { tags });
    $documents = await listDocuments();
  }

  async function setCategory() {
    if (!$currentDocument || !categoryPathInput.trim()) return;
    const leafId = await ensureCategoryPath(categoryPathInput.trim());
    const doc = await updateDocument($currentDocument.id, { category_id: leafId });
    $currentDocument = doc;
    categoryPathInput = "";
    editingCategory = false;
    $documents = await listDocuments();
    $categoriesStore = await listCategories();
  }

  async function clearCategory() {
    if (!$currentDocument) return;
    const doc = await updateDocument($currentDocument.id, { category_id: null });
    $currentDocument = doc;
    $documents = await listDocuments();
  }
</script>

{#if $currentDocument}
  <div class="topbar">
    <div class="topbar-row">
      <input
        class="title-input"
        type="text"
        bind:value={title}
        onblur={saveTitle}
        onkeydown={(e) => e.key === "Enter" && saveTitle()}
        placeholder="Untitled"
      />
      {#if categoryLabel}
        <span class="category-chip">
          {categoryLabel}
          <button onclick={clearCategory}>×</button>
        </span>
      {:else}
        <button
          class="cat-btn"
          onclick={() => (editingCategory = !editingCategory)}
        >+ category</button>
      {/if}
    </div>
    {#if editingCategory}
      <div class="topbar-row cat-row">
        <input
          class="cat-input"
          type="text"
          bind:value={categoryPathInput}
          placeholder="e.g. poems/2026/March"
          onkeydown={(e) => e.key === "Enter" && setCategory()}
        />
        <button class="cat-set-btn" onclick={setCategory}>Set</button>
      </div>
    {/if}
    <div class="topbar-row tags-row">
      <TagInput id="tag-input" bind:tags onchange={saveTags} />
    </div>
  </div>
{/if}

<style>
  .topbar {
    background: #222;
    border-bottom: 1px solid #333;
    padding: 8px 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex-shrink: 0;
  }

  .topbar-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .title-input {
    flex: 1;
    background: transparent;
    border: none;
    color: #d4d4d4;
    font-family: inherit;
    font-size: 1.1em;
    font-weight: bold;
    padding: 2px 0;
    outline: none;
  }

  .title-input::placeholder {
    color: #666;
  }

  .title-input:focus {
    border-bottom: 1px solid #55aa99;
  }

  .category-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    border: 1px solid #555;
    border-radius: 3px;
    font-size: 0.8em;
    color: #888;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .category-chip button {
    background: none;
    border: none;
    color: #666;
    cursor: pointer;
    font-family: inherit;
    padding: 0;
    font-size: 1em;
  }

  .category-chip button:hover {
    color: #d4d4d4;
  }

  .cat-btn {
    background: none;
    border: 1px solid #444;
    color: #666;
    cursor: pointer;
    padding: 2px 8px;
    font-family: inherit;
    font-size: 0.8em;
    border-radius: 3px;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .cat-btn:hover {
    color: #d4d4d4;
    border-color: #666;
  }

  .cat-row {
    gap: 4px;
  }

  .cat-input {
    flex: 1;
    background: #1a1a1a;
    border: 1px solid #444;
    color: #d4d4d4;
    padding: 3px 6px;
    font-family: inherit;
    font-size: 0.8em;
  }

  .cat-input::placeholder {
    color: #666;
  }

  .cat-set-btn {
    background: #333;
    border: 1px solid #555;
    color: #d4d4d4;
    padding: 3px 8px;
    cursor: pointer;
    font-family: inherit;
    font-size: 0.8em;
    border-radius: 3px;
  }

  .cat-set-btn:hover {
    background: #444;
  }

  .tags-row {
    font-size: 0.85em;
  }
</style>
