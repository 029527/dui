<script lang="ts">
  import { tick } from "svelte";

  interface Props {
    packageName: string;
    lines: string[];
  }

  let { packageName, lines }: Props = $props();

  let logEl: HTMLDivElement | undefined = $state();

  $effect(() => {
    // Re-run whenever lines changes; auto-scroll to bottom after DOM update.
    lines;
    tick().then(() => {
      if (logEl) logEl.scrollTop = logEl.scrollHeight;
    });
  });
</script>

<div class="overlay" style="animation: fade-in 0.12s ease">
  <div class="dialog" style="animation: slide-up 0.15s ease">
    <div class="dialog-header">
      <div class="spinner"></div>
      <span class="title">Uninstalling <code>{packageName}</code></span>
    </div>
    <div class="log" bind:this={logEl}>
      {#each lines as line}
        <div class="line">{line || "\u00a0"}</div>
      {/each}
      {#if lines.length === 0}
        <div class="waiting">Waiting for output...</div>
      {/if}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
    backdrop-filter: blur(2px);
  }
  .dialog {
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    width: min(620px, 92vw);
    max-height: 72vh;
    display: flex;
    flex-direction: column;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.4), 0 0 0 1px rgba(255,255,255,0.03) inset;
    overflow: hidden;
  }
  .dialog-header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 11px 14px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  .spinner {
    width: 13px;
    height: 13px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.65s linear infinite;
    flex-shrink: 0;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
  .title {
    font-size: 12px;
    color: var(--text-secondary);
  }
  code {
    font-family: var(--font-mono);
    color: var(--text);
    font-size: 12px;
  }
  .log {
    overflow-y: auto;
    padding: 10px 14px;
    flex: 1;
    min-height: 120px;
  }
  .line {
    font-family: var(--font-mono);
    font-size: 10.5px;
    line-height: 1.65;
    color: var(--text-secondary);
    white-space: pre-wrap;
    word-break: break-all;
  }
  .waiting {
    font-size: 11px;
    color: var(--text-faint);
    font-style: italic;
    padding-top: 4px;
  }
</style>
