<script lang="ts">
  import { categoryTree, categories, documents, selectedDocumentId } from "$lib/stores";
  import { createCategory, listCategories } from "$lib/api";
  import CategoryNode from "./CategoryNode.svelte";

  let adding = $state(false);
  let newName = $state("");

  let allDocs = $derived($documents);
  let uncategorized = $derived(allDocs.filter((d) => d.category_id === null));

  async function handleAdd() {
    if (!newName.trim()) return;
    await createCategory(newName.trim());
    newName = "";
    adding = false;
    $categories = await listCategories();
  }

  function selectDoc(id: number) {
    $selectedDocumentId = id;
  }
</script>

<div class="category-tree">
  <div class="tree-header">
    <span class="tree-label">Categories</span>
    <button class="add-btn" onclick={() => (adding = !adding)} title="Add root category">+</button>
  </div>

  {#if adding}
    <div class="add-form">
      <input
        type="text"
        bind:value={newName}
        placeholder="Category name"
        onkeydown={(e) => e.key === "Enter" && handleAdd()}
      />
    </div>
  {/if}

  {#each $categoryTree as node (node.id)}
    <CategoryNode {node} {allDocs} />
  {/each}

  {#if uncategorized.length > 0}
    <div class="uncategorized">
      <span class="uncat-label">Uncategorized</span>
      {#each uncategorized as doc (doc.id)}
        <button
          class="doc-item"
          class:selected={$selectedDocumentId === doc.id}
          onclick={() => selectDoc(doc.id)}
        >{doc.title}</button>
      {/each}
    </div>
  {/if}

  {#if $categoryTree.length === 0 && uncategorized.length === 0}
    <div class="empty">No documents yet.</div>
  {/if}
</div>

<style>
  .category-tree {
    overflow-y: auto;
    flex: 1;
    padding: 4px 0;
  }

  .tree-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 16px 8px;
  }

  .tree-label {
    font-size: 0.8em;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .add-btn {
    background: none;
    border: none;
    color: #666;
    cursor: pointer;
    font-size: 1em;
    padding: 0 4px;
    font-family: inherit;
  }

  .add-btn:hover {
    color: #d4d4d4;
  }

  .add-form {
    padding: 0 16px 8px;
  }

  .add-form input {
    background: #1a1a1a;
    border: 1px solid #444;
    color: #d4d4d4;
    padding: 4px 8px;
    font-family: inherit;
    font-size: 0.85em;
    width: 100%;
    box-sizing: border-box;
  }

  .uncategorized {
    padding: 8px 0 0 12px;
    border-top: 1px solid #333;
    margin-top: 4px;
  }

  .uncat-label {
    display: block;
    font-size: 0.8em;
    color: #666;
    padding: 0 4px 4px;
    font-style: italic;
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

  .empty {
    padding: 8px 16px;
    color: #666;
    font-size: 0.85em;
    font-style: italic;
  }
</style>
