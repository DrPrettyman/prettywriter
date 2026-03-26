<script lang="ts">
  import { currentDocument, spellcheckEnabled, editorFontSize, editorWidth } from "$lib/stores";
  import { wordCount, lineCount } from "$lib/utils";

  const widthLabels = ["Narrow", "Medium", "Wide", "Full"];

  let words = $derived($currentDocument ? wordCount($currentDocument.body) : 0);
  let lines = $derived($currentDocument ? lineCount($currentDocument.body) : 0);

  function zoomOut() { $editorFontSize = Math.max($editorFontSize - 2, 10); }
  function zoomIn() { $editorFontSize = Math.min($editorFontSize + 2, 40); }
  function cycleWidth() { $editorWidth = ($editorWidth + 1) % widthLabels.length; }
</script>

{#if $currentDocument}
  <div class="status-bar">
    <span class="stat">{words} words</span>
    <span class="stat">{lines} lines</span>
    <span class="zoom">
      <button class="zoom-btn" onclick={zoomOut} title="Decrease font size">−</button>
      <span class="zoom-label">{$editorFontSize}px</span>
      <button class="zoom-btn" onclick={zoomIn} title="Increase font size">+</button>
    </span>
    <button class="width-toggle" onclick={cycleWidth} title="Cycle editor width">
      {widthLabels[$editorWidth]}
    </button>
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

  .zoom {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .zoom-btn {
    background: none;
    border: 1px solid #444;
    color: #888;
    width: 22px;
    height: 22px;
    padding: 0;
    cursor: pointer;
    font-family: inherit;
    font-size: 1em;
    border-radius: 3px;
    line-height: 1;
  }

  .zoom-btn:hover {
    color: #d4d4d4;
    border-color: #666;
  }

  .zoom-label {
    font-size: 0.9em;
    min-width: 32px;
    text-align: center;
  }

  .width-toggle {
    background: none;
    border: 1px solid #444;
    color: #888;
    padding: 2px 8px;
    cursor: pointer;
    font-family: inherit;
    font-size: 1em;
    border-radius: 3px;
  }

  .width-toggle:hover {
    color: #d4d4d4;
    border-color: #666;
  }

  .spellcheck-toggle {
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
