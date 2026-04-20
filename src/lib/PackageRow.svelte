<script lang="ts">
  import type { PackageInfo } from "./types";

  interface Props {
    pkg: PackageInfo;
    selected: boolean;
    onclick: () => void;
  }

  let { pkg, selected, onclick }: Props = $props();

  function formatSize(kb: number): string {
    if (kb >= 1024 * 1024) {
      return (kb / (1024 * 1024)).toFixed(1) + " G";
    }
    if (kb >= 1024) {
      return (kb / 1024).toFixed(1) + " M";
    }
    if (kb === 0) return "—";
    return kb + " K";
  }
</script>

<button class="row" class:selected onclick={onclick}>
  <div class="left">
    <span class="name">{pkg.name}</span>
    <span class="secondary">
      {#if pkg.desktop_name}
        {pkg.desktop_name}
      {:else}
        {pkg.summary}
      {/if}
    </span>
  </div>
  <div class="right-info">
    <span class="source-badge badge-{pkg.source}">{pkg.source}</span>
    <span class="size">{formatSize(pkg.installed_size_kb)}</span>
  </div>
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    height: 38px;
    padding: 0 10px;
    background: transparent;
    border: none;
    border-radius: 0;
    color: var(--text);
    text-align: left;
    font-size: 13px;
    border-bottom: 1px solid var(--border-subtle);
    gap: 8px;
    transition: background var(--transition);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.selected {
    background: var(--bg-selected);
    border-left: 2px solid var(--accent);
    padding-left: 8px;
  }
  .row.selected:hover {
    background: var(--bg-selected-hover);
  }
  .left {
    display: flex;
    flex-direction: column;
    min-width: 0;
    gap: 0;
  }
  .name {
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-weight: 500;
    line-height: 1.3;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text);
  }
  .row.selected .name {
    color: var(--accent-text);
  }
  .secondary {
    font-size: 10px;
    line-height: 1.2;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 220px;
  }
  .right-info {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-shrink: 0;
  }
  .source-badge {
    font-size: 8px;
    font-family: var(--font-mono);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 1px 4px;
    border-radius: 2px;
    line-height: 1.4;
  }
  .badge-deb {
    color: var(--deb);
    background: var(--deb-bg);
  }
  .badge-snap {
    color: var(--snap);
    background: var(--snap-bg);
  }
  .size {
    font-size: 10px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-weight: 400;
    min-width: 36px;
    text-align: right;
  }
</style>
