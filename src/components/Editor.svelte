<script lang="ts">
  import { tick, onMount } from "svelte";
  import { currentDocument, spellcheckEnabled, documents, editorFontSize, editorWidth } from "$lib/stores";

  const widthSteps = ["480px", "600px", "720px", "none", "none"];
  let maxWidth = $derived(widthSteps[$editorWidth] ?? "none");
  import { updateDocument, listDocuments } from "$lib/api";

  let body = $state("");
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let textareaEl: HTMLTextAreaElement | undefined = $state();
  // Track which doc ID the pending body edit belongs to
  let dirtyDocId: number | null = null;
  let dirtyBody: string = "";

  function flushSave() {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    if (dirtyDocId !== null) {
      const id = dirtyDocId;
      const b = dirtyBody;
      dirtyDocId = null;
      updateDocument(id, { body: b }).then(() => listDocuments().then((d) => ($documents = d)));
    }
  }

  $effect(() => {
    if ($currentDocument) {
      // Flush any pending save for the *previous* document before loading the new one
      flushSave();
      body = $currentDocument.body;
      focusEnd();
    }
  });

  async function focusEnd() {
    await tick();
    if (textareaEl) {
      textareaEl.focus();
      textareaEl.selectionStart = textareaEl.selectionEnd = textareaEl.value.length;
    }
  }

  function handleInput() {
    if (saveTimer) clearTimeout(saveTimer);
    dirtyDocId = $currentDocument?.id ?? null;
    dirtyBody = body;
    saveTimer = setTimeout(save, 800);
  }

  async function save() {
    saveTimer = null;
    if (!$currentDocument) return;
    dirtyDocId = null;
    await updateDocument($currentDocument.id, { body });
    $documents = await listDocuments();
  }

  // Flush pending save on window close
  onMount(() => {
    function onBeforeUnload() { flushSave(); }
    window.addEventListener("beforeunload", onBeforeUnload);
    return () => window.removeEventListener("beforeunload", onBeforeUnload);
  });

  function handleKeydown(e: KeyboardEvent) {
    // Tab inserts spaces
    if (e.key === "Tab") {
      e.preventDefault();
      const target = e.target as HTMLTextAreaElement;
      const start = target.selectionStart;
      const end = target.selectionEnd;
      body = body.substring(0, start) + "    " + body.substring(end);
      // Restore cursor position after tick
      requestAnimationFrame(() => {
        target.selectionStart = target.selectionEnd = start + 4;
      });
    }
  }
</script>

{#if $currentDocument}
  <div class="editor-container">
    <textarea
      class="editor"
      style="font-size: {$editorFontSize}px; max-width: {maxWidth}"
      bind:this={textareaEl}
      bind:value={body}
      oninput={handleInput}
      onkeydown={handleKeydown}
      spellcheck={$spellcheckEnabled}
      placeholder="Start writing..."
    ></textarea>
  </div>
{/if}

<style>
  .editor-container {
    flex: 1;
    display: flex;
    justify-content: center;
    overflow: hidden;
  }

  .editor {
    flex: 1;
    background: #1a1a1a;
    color: #d4d4d4;
    border: none;
    outline: none;
    resize: none;
    font-family: "JetBrains Mono", monospace;
    font-size: 16px;
    line-height: 1.8;
    padding: 40px 80px;
    caret-color: #55aa99;
    tab-size: 4;
  }

  .editor::placeholder {
    color: #666;
  }

  /* Scrollbar styling */
  .editor::-webkit-scrollbar {
    width: 8px;
  }

  .editor::-webkit-scrollbar-track {
    background: #1a1a1a;
  }

  .editor::-webkit-scrollbar-thumb {
    background: #333;
    border-radius: 4px;
  }
</style>
