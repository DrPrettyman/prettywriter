<script lang="ts">
  import { categoryTree, categories } from "$lib/stores";
  import { createCategory, listCategories } from "$lib/api";
  import CategoryNode from "./CategoryNode.svelte";

  let adding = $state(false);
  let newName = $state("");

  async function handleAdd() {
    if (!newName.trim()) return;
    await createCategory(newName.trim());
    newName = "";
    adding = false;
    $categories = await listCategories();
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
    <CategoryNode {node} />
  {:else}
    <div class="empty">No categories.</div>
  {/each}
</div>

<style>
  .category-tree {
    border-top: 1px solid #333;
    padding: 8px 0;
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

  .empty {
    padding: 8px 16px;
    color: #666;
    font-size: 0.85em;
    font-style: italic;
  }
</style>
