<script lang="ts">
  import { currentDocument, spellcheckEnabled } from "$lib/stores";
  import { wordCount, lineCount } from "$lib/utils";

  let words = $derived($currentDocument ? wordCount($currentDocument.body) : 0);
  let lines = $derived($currentDocument ? lineCount($currentDocument.body) : 0);
</script>

{#if $currentDocument}
  <div class="status-bar">
    <span class="stat">{words} words</span>
    <span class="stat">{lines} lines</span>
    <button
      class="spellcheck-toggle"
      class:active={$spellcheckEnabled}
      onclick={() => ($spellcheckEnabled = !$spellcheckEnabled)}
    >
      Spellcheck: {$spellcheckEnabled ? "On" : "Off"}
    </button>
  </div>
{/if}

<style>
  .status-bar {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 4px 16px;
    background: #111;
    border-top: 1px solid #333;
    font-size: 0.8em;
    color: #888;
  }

  .stat {
    color: #888;
  }

  .spellcheck-toggle {
    margin-left: auto;
    background: none;
    border: 1px solid #444;
    color: #888;
    padding: 2px 8px;
    cursor: pointer;
    font-family: inherit;
    font-size: 1em;
    border-radius: 3px;
  }

  .spellcheck-toggle.active {
    color: #55aa99;
    border-color: #55aa99;
  }

  .spellcheck-toggle:hover {
    color: #d4d4d4;
  }
</style>
