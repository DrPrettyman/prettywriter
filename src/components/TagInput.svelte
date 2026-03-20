<script lang="ts">
  let { tags = $bindable(), onchange, id }: { tags: string[]; onchange?: () => void; id?: string } = $props();

  let input = $state("");

  function addTag() {
    const trimmed = input.trim();
    if (trimmed && !tags.includes(trimmed)) {
      tags = [...tags, trimmed];
      input = "";
      onchange?.();
    }
  }

  function removeTag(tag: string) {
    tags = tags.filter((t) => t !== tag);
    onchange?.();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      addTag();
    } else if (e.key === "Backspace" && !input && tags.length > 0) {
      removeTag(tags[tags.length - 1]);
    }
  }
</script>

<div class="tag-input">
  {#each tags as tag}
    <span class="chip">
      {tag}
      <button class="remove" onclick={() => removeTag(tag)}>×</button>
    </span>
  {/each}
  <input
    {id}
    type="text"
    bind:value={input}
    placeholder={tags.length === 0 ? "Add tags..." : ""}
    onkeydown={handleKeydown}
  />
</div>

<style>
  .tag-input {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
    background: #1a1a1a;
    border: 1px solid #444;
    padding: 4px 6px;
    min-height: 32px;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 2px 8px;
    border: 1px solid #555;
    border-radius: 3px;
    color: #d4d4d4;
    font-size: 0.85em;
  }

  .remove {
    background: none;
    border: none;
    color: #888;
    cursor: pointer;
    padding: 0 2px;
    font-family: inherit;
    font-size: 1em;
  }

  .remove:hover {
    color: #d4d4d4;
  }

  input {
    flex: 1;
    min-width: 80px;
    background: none;
    border: none;
    color: #d4d4d4;
    outline: none;
    font-family: inherit;
    font-size: 0.85em;
    padding: 2px;
  }

  input::placeholder {
    color: #666;
  }
</style>
