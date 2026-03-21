<script lang="ts">
  import type { CategoryTreeNode, DocumentSummary } from "$lib/types";
  import { deleteCategory, createCategory } from "$lib/api";
  import { categories, documents, selectedDocumentId } from "$lib/stores";
  import { listCategories } from "$lib/api";
  import CategoryNode from "./CategoryNode.svelte";

  let { node, allDocs = [] }: { node: CategoryTreeNode; allDocs?: DocumentSummary[] } = $props();

  let expanded = $state(false);
  let adding = $state(false);
  let newName = $state("");

  // Collect all descendant category IDs (this node + all children recursively)
  function collectIds(n: CategoryTreeNode): number[] {
    let ids = [n.id];
    for (const child of n.children) {
      ids = ids.concat(collectIds(child));
    }
    return ids;
  }

  let descendantIds = $derived(collectIds(node));
  let directDocs = $derived(allDocs.filter((d) => d.category_id === node.id));
  let hasContent = $derived(directDocs.length > 0 || node.children.length > 0);

  function toggle() {
    expanded = !expanded;
  }

  function selectDoc(id: number) {
    $selectedDocumentId = id;
  }

  async function handleDelete() {
    await deleteCategory(node.id);
    $categories = await listCategories();
  }

  async function handleAdd() {
    if (!newName.trim()) return;
    await createCategory(newName.trim(), node.id);
    newName = "";
    adding = false;
    expanded = true;
    $categories = await listCategories();
  }
</script>

<div class="category-node">
  <div class="node-row">
    {#if hasContent}
      <button class="toggle" onclick={toggle}>
        {expanded ? "▾" : "▸"}
      </button>
    {:else}
      <span class="toggle-spacer"></span>
    {/if}
    <span class="node-name">{node.name}</span>
    <button class="node-action" onclick={() => (adding = !adding)} title="Add subcategory">+</button>
    <button class="node-action" onclick={handleDelete} title="Delete category">×</button>
  </div>

  {#if adding}
    <div class="add-form">
      <input
        type="text"
        bind:value={newName}
        placeholder="Subcategory name"
        onkeydown={(e) => e.key === "Enter" && handleAdd()}
      />
    </div>
  {/if}

  {#if expanded}
    <div class="children">
      {#each node.children as child (child.id)}
        <CategoryNode node={child} {allDocs} />
      {/each}
      {#each directDocs as doc (doc.id)}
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
  .category-node {
    padding-left: 12px;
  }

  .node-row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 3px 0;
  }

  .toggle {
    background: none;
    border: none;
    color: #888;
    cursor: pointer;
    padding: 0;
    width: 16px;
    font-size: 0.85em;
    font-family: inherit;
  }

  .toggle-spacer {
    width: 16px;
    display: inline-block;
  }

  .node-name {
    flex: 1;
    color: #d4d4d4;
    font-size: 0.9em;
  }

  .node-action {
    background: none;
    border: none;
    color: #666;
    cursor: pointer;
    padding: 0 2px;
    font-size: 0.85em;
    font-family: inherit;
    visibility: hidden;
  }

  .node-row:hover .node-action {
    visibility: visible;
  }

  .node-action:hover {
    color: #d4d4d4;
  }

  .add-form {
    padding-left: 20px;
    padding-top: 2px;
    padding-bottom: 4px;
  }

  .add-form input {
    background: #1a1a1a;
    border: 1px solid #444;
    color: #d4d4d4;
    padding: 3px 6px;
    font-family: inherit;
    font-size: 0.85em;
    width: 140px;
  }

  .children {
    padding-left: 4px;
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
</style>
