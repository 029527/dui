<script lang="ts">
  import type { PackageDetails, UninstallMode } from "./types";

  interface Props {
    details: PackageDetails | null;
    loading: boolean;
    onuninstall: (mode: UninstallMode) => void;
  }

  let { details, loading, onuninstall }: Props = $props();

  function formatSize(kb: number): string {
    if (kb >= 1024 * 1024) {
      return (kb / (1024 * 1024)).toFixed(1) + " GB";
    }
    if (kb >= 1024) {
      return (kb / 1024).toFixed(1) + " MB";
    }
    if (kb === 0) return "—";
    return kb + " KB";
  }

  let isSnap = $derived(details?.source === "snap");
</script>

<div class="detail-view">
  {#if loading}
    <div class="placeholder">
      <div class="loading-dot"></div>
      <span>Loading details</span>
    </div>
  {:else if !details}
    <div class="placeholder">
      <svg class="empty-icon" width="32" height="32" viewBox="0 0 24 24" fill="none">
        <rect x="3" y="3" width="18" height="18" rx="3" stroke="currentColor" stroke-width="1.2"/>
        <path d="M8 12h8M12 8v8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
      </svg>
      <span>Select a package</span>
    </div>
  {:else}
    <div class="content" style="animation: slide-up 0.2s ease">
      <!-- Header -->
      <div class="header">
        <h2 class="pkg-name">{details.name}</h2>
        <span class="pkg-version">{details.version}</span>
        <span class="source-badge badge-{details.source}">{details.source}</span>
      </div>

      <!-- Meta chips -->
      <div class="meta-row">
        {#if details.architecture}
          <span class="chip">
            <svg width="10" height="10" viewBox="0 0 16 16" fill="none"><rect x="2" y="2" width="12" height="12" rx="2" stroke="currentColor" stroke-width="1.3"/></svg>
            {details.architecture}
          </span>
        {/if}
        <span class="chip">
          <svg width="10" height="10" viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8" r="6" stroke="currentColor" stroke-width="1.3"/><path d="M8 5v3l2 2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></svg>
          {formatSize(details.installed_size_kb)}
        </span>
        {#if !isSnap && details.section}
          <span class="chip">{details.section}</span>
        {/if}
        {#if !isSnap && details.priority}
          <span class="chip priority-{details.priority}">{details.priority}</span>
        {/if}
        {#if isSnap && details.confinement}
          <span class="chip chip-confinement">{details.confinement}</span>
        {/if}
      </div>

      <!-- Snap-specific info -->
      {#if isSnap}
        <div class="snap-meta">
          {#if details.publisher}
            <div class="snap-field">
              <span class="snap-label">Publisher</span>
              <span class="snap-value">{details.publisher}</span>
            </div>
          {/if}
          {#if details.tracking}
            <div class="snap-field">
              <span class="snap-label">Channel</span>
              <span class="snap-value">{details.tracking}</span>
            </div>
          {/if}
          {#if details.snap_id}
            <div class="snap-field">
              <span class="snap-label">Snap ID</span>
              <span class="snap-value mono">{details.snap_id}</span>
            </div>
          {/if}
        </div>
      {/if}

      {#if details.homepage}
        <a class="homepage" href={details.homepage} target="_blank" rel="noopener">
          <svg width="11" height="11" viewBox="0 0 16 16" fill="none">
            <path d="M6 3H4a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1v-2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
            <path d="M9 2h5v5M14 2L7 9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
          {details.homepage}
        </a>
      {/if}

      {#if isSnap && details.store_url}
        <a class="homepage" href={details.store_url} target="_blank" rel="noopener">
          <svg width="11" height="11" viewBox="0 0 16 16" fill="none">
            <path d="M6 3H4a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1v-2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
            <path d="M9 2h5v5M14 2L7 9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
          {details.store_url}
        </a>
      {/if}

      <!-- Description -->
      <div class="section">
        <div class="section-label">Description</div>
        <pre class="description">{details.description}</pre>
      </div>

      <!-- Dependencies (deb only) -->
      {#if !isSnap && details.depends.length > 0}
        <div class="section">
          <div class="section-label">Depends <span class="count">{details.depends.length}</span></div>
          <div class="tags">
            {#each details.depends as dep}
              <span class="tag">{dep}</span>
            {/each}
          </div>
        </div>
      {/if}

      {#if !isSnap && details.pre_depends.length > 0}
        <div class="section">
          <div class="section-label">Pre-Depends <span class="count">{details.pre_depends.length}</span></div>
          <div class="tags">
            {#each details.pre_depends as dep}
              <span class="tag">{dep}</span>
            {/each}
          </div>
        </div>
      {/if}

      {#if !isSnap && details.recommends.length > 0}
        <div class="section">
          <div class="section-label">Recommends <span class="count">{details.recommends.length}</span></div>
          <div class="tags">
            {#each details.recommends as dep}
              <span class="tag">{dep}</span>
            {/each}
          </div>
        </div>
      {/if}

      {#if !isSnap && details.reverse_depends.length > 0}
        <div class="section">
          <div class="section-label">
            Reverse Depends <span class="count warn">{details.reverse_depends.length}</span>
          </div>
          <div class="tags">
            {#each details.reverse_depends as dep}
              <span class="tag tag-reverse">{dep}</span>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Action buttons -->
      <div class="actions">
        {#if isSnap}
          <button class="btn btn-remove" onclick={() => onuninstall("remove")}>
            <svg width="12" height="12" viewBox="0 0 16 16" fill="none">
              <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
            </svg>
            Remove
          </button>
        {:else}
          <button class="btn btn-remove" onclick={() => onuninstall("remove")}>
            <svg width="12" height="12" viewBox="0 0 16 16" fill="none">
              <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
            </svg>
            Remove
          </button>
          <button class="btn btn-purge" onclick={() => onuninstall("purge")}>
            <svg width="12" height="12" viewBox="0 0 16 16" fill="none">
              <path d="M3 6h10l-1 8H4L3 6zM2 4h12M6 4V2h4v2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            Purge
          </button>
          <button class="btn btn-purge-deep" onclick={() => onuninstall("purge_autoremove")}>
            <svg width="12" height="12" viewBox="0 0 16 16" fill="none">
              <path d="M3 6h10l-1 8H4L3 6zM2 4h12M6 4V2h4v2M6 8v4M10 8v4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            Purge + Autoremove
          </button>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .detail-view {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
    padding: 14px 16px;
  }

  /* ── Placeholder ── */
  .placeholder {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 100%;
    color: var(--text-faint);
    font-size: 12px;
    user-select: none;
  }
  .empty-icon {
    opacity: 0.3;
  }
  .loading-dot {
    width: 16px;
    height: 16px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.6s linear infinite;
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  /* ── Content ── */
  .content {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  /* ── Header ── */
  .header {
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex-wrap: wrap;
  }
  .pkg-name {
    font-size: 16px;
    font-family: var(--font-mono);
    font-weight: 600;
    color: var(--accent-text);
    letter-spacing: -0.01em;
  }
  .pkg-version {
    font-size: 11px;
    font-family: var(--font-mono);
    color: var(--text-muted);
    background: var(--bg-inset);
    padding: 1px 6px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
  }
  .source-badge {
    font-size: 9px;
    font-family: var(--font-mono);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 1px 5px;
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

  /* ── Meta chips ── */
  .meta-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 10.5px;
    font-family: var(--font-mono);
    color: var(--text-secondary);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    padding: 2px 7px;
    border-radius: var(--radius-sm);
  }
  .chip-confinement {
    color: var(--snap);
    border-color: var(--snap);
    background: var(--snap-bg);
  }

  /* ── Snap meta ── */
  .snap-meta {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .snap-field {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
  }
  .snap-label {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
    min-width: 70px;
  }
  .snap-value {
    color: var(--text);
  }
  .snap-value.mono {
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-secondary);
  }

  /* ── Homepage ── */
  .homepage {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    color: var(--accent-text);
    text-decoration: none;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .homepage:hover {
    text-decoration: underline;
  }

  /* ── Sections ── */
  .section {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .section-label {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .count {
    font-size: 9px;
    font-family: var(--font-mono);
    background: var(--bg-inset);
    color: var(--text-secondary);
    padding: 0 4px;
    border-radius: 2px;
    font-weight: 500;
  }
  .count.warn {
    background: var(--remove-bg);
    color: var(--remove);
  }

  /* ── Description ── */
  .description {
    font-size: 12px;
    line-height: 1.55;
    white-space: pre-wrap;
    word-wrap: break-word;
    font-family: var(--font-ui);
    color: var(--text);
    background: var(--bg-elevated);
    padding: 8px 10px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
  }

  /* ── Tags ── */
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
  }
  .tag {
    font-size: 10px;
    font-family: var(--font-mono);
    padding: 1px 6px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    border-radius: 2px;
    color: var(--text-secondary);
    line-height: 1.5;
  }
  .tag-reverse {
    border-color: var(--remove);
    color: var(--remove);
    background: var(--remove-bg);
  }

  /* ── Action buttons ── */
  .actions {
    display: flex;
    gap: 6px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
    flex-wrap: wrap;
    margin-top: 2px;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 5px 12px;
    font-size: 11.5px;
    font-weight: 500;
    border-radius: var(--radius);
    transition: all var(--transition);
  }

  /* Remove — mild (outlined) */
  .btn-remove {
    background: var(--remove-bg);
    color: var(--remove);
    border: 1px solid var(--remove);
  }
  .btn-remove:hover {
    background: var(--remove);
    color: #fff;
  }

  /* Purge — serious (solid) */
  .btn-purge {
    background: var(--purge);
    color: #fff;
  }
  .btn-purge:hover {
    background: var(--purge-hover);
  }

  /* Purge+Autoremove — most destructive (dark solid) */
  .btn-purge-deep {
    background: var(--purge-deep);
    color: #fff;
  }
  .btn-purge-deep:hover {
    background: var(--purge-deep-hover);
  }
</style>
