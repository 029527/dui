<script lang="ts">
  interface Props {
    total: number;
    shown: number;
    debCount: number;
    snapCount: number;
    message?: string;
    detail?: string;
    ondetail?: () => void;
  }

  let { total, shown, debCount, snapCount, message = "", detail = "", ondetail }: Props = $props();

  let isError = $derived(message.startsWith("Error"));
  let isWarning = $derived(message.startsWith("Warning:"));
  let isSuccess = $derived(message.startsWith("Successfully"));
  let hasDetail = $derived(detail.length > 0);
</script>

<div class="status-bar">
  <div class="left">
    <span class="dot"></span>
    <span class="counts">
      {#if total === shown}
        {total} packages
        {#if snapCount > 0}
          <span class="source-detail">({debCount} apt · {snapCount} snap)</span>
        {/if}
      {:else}
        <strong>{shown}</strong> / {total}
        {#if snapCount > 0}
          <span class="source-detail">({debCount} apt · {snapCount} snap)</span>
        {/if}
      {/if}
    </span>
  </div>
  {#if message}
    <div class="message-group">
      <span class="message" class:error={isError} class:warning={isWarning} class:success={isSuccess}>
        {message}
      </span>
      {#if hasDetail}
        <button class="btn-detail" onclick={ondetail} title="Show full details">Details</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .status-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 10px;
    height: 24px;
    background: var(--bg-surface);
    border-top: 1px solid var(--border);
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
    user-select: none;
    gap: 12px;
  }
  .left {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--success);
    flex-shrink: 0;
  }
  .counts {
    font-family: var(--font-mono);
    font-size: 10.5px;
  }
  .counts strong {
    color: var(--text-secondary);
    font-weight: 600;
  }
  .source-detail {
    color: var(--text-faint);
    font-size: 10px;
  }
  .message-group {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    overflow: hidden;
  }
  .message {
    font-size: 10.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .message.error {
    color: var(--purge);
  }
  .message.warning {
    color: var(--remove);
  }
  .message.success {
    color: var(--success);
  }
  .btn-detail {
    font-size: 9.5px;
    font-family: var(--font-mono);
    font-weight: 500;
    padding: 1px 6px;
    border-radius: var(--radius-sm);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    color: var(--text-muted);
    flex-shrink: 0;
    line-height: 1.5;
  }
  .btn-detail:hover {
    background: var(--bg-hover);
    color: var(--text-secondary);
  }
</style>
