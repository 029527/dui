<script lang="ts">
  import type { UninstallMode, PackageSource } from "./types";

  interface Props {
    packageName: string;
    mode: UninstallMode;
    source: PackageSource;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { packageName, mode, source, onconfirm, oncancel }: Props = $props();

  let isSnap = $derived(source === "snap");

  const modeLabels: Record<UninstallMode, string> = {
    remove: "Remove",
    purge: "Purge",
    purge_autoremove: "Purge + Autoremove",
  };

  const modeDescriptions: Record<UninstallMode, string> = {
    remove: "Remove the package but keep configuration files.",
    purge: "Remove the package and its configuration files.",
    purge_autoremove:
      "Remove the package, its configuration files, and all unused dependencies.",
  };

  const modeLevel: Record<UninstallMode, string> = {
    remove: "caution",
    purge: "danger",
    purge_autoremove: "critical",
  };

  let displayLabel = $derived(isSnap ? "Snap Remove" : modeLabels[mode]);
  let displayDesc = $derived(
    isSnap
      ? "Remove this Snap package and all its data."
      : modeDescriptions[mode]
  );
  let displayLevel = $derived(isSnap ? "caution" : modeLevel[mode]);

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") oncancel();
    if (e.key === "Enter") onconfirm();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="overlay" role="dialog" aria-modal="true" style="animation: fade-in 0.12s ease">
  <div class="dialog" style="animation: slide-up 0.15s ease">
    <div class="dialog-header">
      <div class="warning-icon {displayLevel}">
        <svg width="18" height="18" viewBox="0 0 16 16" fill="none">
          <path d="M8 1.5L14.5 13H1.5L8 1.5z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>
          <path d="M8 6v3" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
          <circle cx="8" cy="11" r="0.7" fill="currentColor"/>
        </svg>
      </div>
      <div>
        <h3>Confirm Uninstall</h3>
        <span class="mode-badge {displayLevel}">{displayLabel}</span>
      </div>
    </div>

    <div class="dialog-body">
      <p class="pkg-name">{packageName}</p>
      <p class="mode-desc">{displayDesc}</p>
    </div>

    <div class="dialog-footer">
      <button class="btn-cancel" onclick={oncancel}>
        Cancel
        <span class="key-hint">Esc</span>
      </button>
      <button class="btn-confirm {displayLevel}" onclick={onconfirm}>
        Uninstall
        <span class="key-hint">Enter</span>
      </button>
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
    padding: 0;
    max-width: 380px;
    width: 90%;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.4), 0 0 0 1px rgba(255,255,255,0.03) inset;
    overflow: hidden;
  }

  /* ── Header ── */
  .dialog-header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 16px 18px 10px;
  }
  .warning-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius);
    flex-shrink: 0;
  }
  .warning-icon.caution {
    color: var(--remove);
    background: var(--remove-bg);
  }
  .warning-icon.danger {
    color: var(--purge);
    background: var(--purge-bg);
  }
  .warning-icon.critical {
    color: var(--purge-deep);
    background: var(--purge-deep-bg);
  }
  h3 {
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    margin-bottom: 2px;
  }
  .mode-badge {
    font-size: 10px;
    font-family: var(--font-mono);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 1px 5px;
    border-radius: 2px;
  }
  .mode-badge.caution {
    color: var(--remove);
    background: var(--remove-bg);
  }
  .mode-badge.danger {
    color: var(--purge);
    background: var(--purge-bg);
  }
  .mode-badge.critical {
    color: var(--purge-deep);
    background: var(--purge-deep-bg);
  }

  /* ── Body ── */
  .dialog-body {
    padding: 6px 18px 16px;
  }
  .pkg-name {
    font-family: var(--font-mono);
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    margin-bottom: 6px;
    word-break: break-all;
  }
  .mode-desc {
    font-size: 12px;
    color: var(--text-secondary);
    line-height: 1.45;
  }

  /* ── Footer ── */
  .dialog-footer {
    display: flex;
    gap: 6px;
    justify-content: flex-end;
    padding: 10px 18px;
    background: var(--bg-inset);
    border-top: 1px solid var(--border);
  }
  .btn-cancel {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    color: var(--text-secondary);
    padding: 6px 14px;
    font-size: 12px;
    border-radius: var(--radius);
  }
  .btn-cancel:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .btn-confirm {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: #fff;
    padding: 6px 14px;
    font-size: 12px;
    font-weight: 600;
    border-radius: var(--radius);
  }
  .btn-confirm.caution {
    background: var(--remove);
  }
  .btn-confirm.caution:hover {
    background: var(--remove-hover);
  }
  .btn-confirm.danger {
    background: var(--purge);
  }
  .btn-confirm.danger:hover {
    background: var(--purge-hover);
  }
  .btn-confirm.critical {
    background: var(--purge-deep);
  }
  .btn-confirm.critical:hover {
    background: var(--purge-deep-hover);
  }
  .key-hint {
    font-size: 9px;
    font-family: var(--font-mono);
    opacity: 0.5;
    padding: 0 3px;
    border: 1px solid currentColor;
    border-radius: 2px;
    line-height: 1.4;
  }
</style>
