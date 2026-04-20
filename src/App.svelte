<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import type { PackageInfo, PackageDetails, UninstallMode, PackageSource } from "./lib/types";
  import PackageList from "./lib/PackageList.svelte";
  import DetailView from "./lib/DetailView.svelte";
  import UninstallDialog from "./lib/UninstallDialog.svelte";
  import StatusBar from "./lib/StatusBar.svelte";
  import ErrorDetailDialog from "./lib/ErrorDetailDialog.svelte";
  import ProgressDialog from "./lib/ProgressDialog.svelte";

  let allPackages: PackageInfo[] = $state([]);
  let filteredPackages: PackageInfo[] = $state([]);
  let selectedName = $state("");
  let selectedSource: PackageSource = $state("deb");
  let details: PackageDetails | null = $state(null);
  let detailLoading = $state(false);
  let searchQuery = $state("");
  let regexError = $state(false);
  let statusMessage = $state("");
  let errorDetail = $state("");
  let showErrorDetail = $state(false);
  let progressLines: string[] = $state([]);
  let showProgress = $state(false);
  let listLoading = $state(true);
  let refreshSpin = $state(false);

  // Source filter
  let activeSource: "all" | PackageSource = $state("all");

  // Uninstall dialog state
  let showUninstallDialog = $state(false);
  let uninstallMode: UninstallMode = $state("remove");

  // Source counts
  let debCount = $derived(allPackages.filter((p) => p.source === "deb").length);
  let snapCount = $derived(allPackages.filter((p) => p.source === "snap").length);

  $effect(() => {
    loadPackages();
  });

  $effect(() => {
    filterPackages(searchQuery, activeSource);
  });

  // Reload package list without touching statusMessage / errorDetail.
  async function reloadPackages() {
    listLoading = true;
    try {
      allPackages = await invoke<PackageInfo[]>("list_packages");
      filterPackages(searchQuery, activeSource);
    } catch (e) {
      statusMessage = `Error: ${e}`;
    } finally {
      listLoading = false;
    }
  }

  async function loadPackages() {
    statusMessage = "";
    errorDetail = "";
    await reloadPackages();
  }

  function filterPackages(query: string, source: "all" | PackageSource) {
    let result = allPackages;

    // Filter by source
    if (source !== "all") {
      result = result.filter((p) => p.source === source);
    }

    // Filter by regex
    if (query.trim()) {
      try {
        const re = new RegExp(query, "i");
        regexError = false;
        result = result.filter(
          (p) => re.test(p.name) || re.test(p.summary) || re.test(p.desktop_name)
        );
      } catch {
        regexError = true;
      }
    } else {
      regexError = false;
    }

    filteredPackages = result;
  }

  async function selectPackage(name: string, source: PackageSource) {
    selectedName = name;
    selectedSource = source;
    detailLoading = true;
    details = null;
    try {
      details = await invoke<PackageDetails>("get_package_details", { name, source });
    } catch (e) {
      statusMessage = `Error: ${e}`;
    } finally {
      detailLoading = false;
    }
  }

  function requestUninstall(mode: UninstallMode) {
    uninstallMode = mode;
    showUninstallDialog = true;
  }

  async function confirmUninstall() {
    showUninstallDialog = false;
    const name = selectedName;
    const source = selectedSource;
    statusMessage = `Uninstalling ${name}...`;
    errorDetail = "";
    progressLines = [];
    showProgress = true;

    // Subscribe to streamed output lines from the backend.
    const unlisten = await listen<string>("uninstall-progress", (event) => {
      progressLines = [...progressLines, event.payload];
    });

    try {
      const result = await invoke<string>("uninstall_package", {
        name,
        mode: uninstallMode,
        source,
      });
      unlisten();
      showProgress = false;

      statusMessage = result.split("\n")[0];

      // For warnings, prepend the structured message before the raw log.
      if (result.startsWith("Warning:") && progressLines.length > 0) {
        errorDetail = result + "\n\n--- dpkg output ---\n" + progressLines.join("\n");
      } else {
        errorDetail = progressLines.join("\n");
      }

      // Package was removed — clear selection and refresh the list from system.
      selectedName = "";
      details = null;
      await reloadPackages();
    } catch (e) {
      unlisten();
      showProgress = false;

      const errStr = String(e);
      statusMessage = `Error: ${errStr.split("\n")[0]}`;
      errorDetail = progressLines.join("\n");
    }
  }

  function cancelUninstall() {
    showUninstallDialog = false;
  }

  function refresh() {
    refreshSpin = true;
    selectedName = "";
    details = null;
    searchQuery = "";
    errorDetail = "";
    loadPackages().then(() => {
      setTimeout(() => { refreshSpin = false; }, 400);
    });
  }
</script>

<div class="app">
  <header class="toolbar">
    <div class="toolbar-left">
      <div class="logo-mark">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <rect x="1" y="1" width="14" height="14" rx="3" stroke="currentColor" stroke-width="1.5" fill="none"/>
          <path d="M5 5h2.5a3 3 0 0 1 0 6H5V5z" stroke="currentColor" stroke-width="1.3" fill="none"/>
        </svg>
      </div>
      <span class="title">DUI</span>
      <span class="subtitle">Debian Uninstaller</span>
      <span class="divider">·</span>
      <a
        class="author"
        href="https://github.com/029527/dui"
        target="_blank"
        rel="noopener noreferrer"
      >029527</a>
    </div>
    <button class="btn-refresh" class:spinning={refreshSpin} onclick={refresh} disabled={listLoading} title="Refresh package list">
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
        <path d="M14 8a6 6 0 1 1-1.5-3.96" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
        <path d="M14 2.5V6h-3.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
    </button>
  </header>

  <div class="search-bar">
    <div class="search-wrapper" class:error={regexError} class:focused={false}>
      <svg class="search-icon" width="14" height="14" viewBox="0 0 16 16" fill="none">
        <circle cx="6.5" cy="6.5" r="5" stroke="currentColor" stroke-width="1.4"/>
        <path d="M10.5 10.5L14.5 14.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
      </svg>
      <input
        type="text"
        class="search-input"
        placeholder="Filter packages... (regex)"
        bind:value={searchQuery}
      />
      {#if searchQuery}
        <button class="search-clear" onclick={() => { searchQuery = ""; }} title="Clear search">
          <svg width="12" height="12" viewBox="0 0 16 16" fill="none">
            <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
        </button>
      {/if}
      {#if regexError}
        <span class="regex-badge">invalid regex</span>
      {/if}
    </div>
    <div class="source-chips">
      <button
        class="source-chip"
        class:active={activeSource === "all"}
        onclick={() => { activeSource = "all"; }}
      >All</button>
      <button
        class="source-chip chip-deb"
        class:active={activeSource === "deb"}
        onclick={() => { activeSource = "deb"; }}
      >APT</button>
      <button
        class="source-chip chip-snap"
        class:active={activeSource === "snap"}
        onclick={() => { activeSource = "snap"; }}
      >Snap</button>
    </div>
  </div>

  <div class="main-content">
    <div class="left-panel">
      {#if listLoading}
        <div class="loading-state">
          <div class="loading-spinner"></div>
          <span>Loading packages</span>
        </div>
      {:else}
        <PackageList
          packages={filteredPackages}
          {selectedName}
          onselect={(name, source) => selectPackage(name, source)}
        />
      {/if}
    </div>
    <div class="right-panel">
      <DetailView
        {details}
        loading={detailLoading}
        onuninstall={requestUninstall}
      />
    </div>
  </div>

  <StatusBar
    total={allPackages.length}
    shown={filteredPackages.length}
    {debCount}
    {snapCount}
    message={statusMessage}
    detail={errorDetail}
    ondetail={() => { showErrorDetail = true; }}
  />
</div>

{#if showProgress}
  <ProgressDialog packageName={selectedName} lines={progressLines} />
{/if}

{#if showUninstallDialog}
  <UninstallDialog
    packageName={selectedName}
    mode={uninstallMode}
    source={selectedSource}
    onconfirm={confirmUninstall}
    oncancel={cancelUninstall}
  />
{/if}

{#if showErrorDetail}
  <ErrorDetailDialog
    text={errorDetail}
    onclose={() => { showErrorDetail = false; }}
  />
{/if}

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
    background: var(--bg-base);
  }

  /* ── Toolbar ── */
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 10px;
    height: 38px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
    user-select: none;
    -webkit-app-region: drag;
  }
  .toolbar-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .logo-mark {
    color: var(--accent);
    display: flex;
    align-items: center;
  }
  .title {
    font-size: 13px;
    font-weight: 700;
    color: var(--text);
    letter-spacing: 0.04em;
    font-family: var(--font-mono);
  }
  .subtitle {
    font-size: 11px;
    color: var(--text-muted);
    font-weight: 400;
  }
  .divider {
    font-size: 11px;
    color: var(--text-faint);
    font-weight: 400;
  }
  .author {
    -webkit-app-region: no-drag;
    font-size: 11px;
    color: var(--text-faint);
    font-weight: 400;
    text-decoration: none;
    font-family: var(--font-mono);
  }
  .author:hover {
    color: var(--accent-text);
  }
  .btn-refresh {
    -webkit-app-region: no-drag;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius);
    color: var(--text-secondary);
    background: transparent;
  }
  .btn-refresh:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .btn-refresh.spinning svg {
    animation: spin 0.5s ease;
  }
  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  /* ── Search ── */
  .search-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  .search-wrapper {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 8px;
    height: 30px;
    flex: 1;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius);
    transition: border-color var(--transition), box-shadow var(--transition);
  }
  .search-wrapper:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-glow);
  }
  .search-wrapper.error {
    border-color: var(--purge);
    box-shadow: 0 0 0 2px var(--purge-bg);
  }
  .search-icon {
    color: var(--text-muted);
    flex-shrink: 0;
  }
  .search-input {
    flex: 1;
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 12px;
    height: 100%;
    font-family: var(--font-mono);
  }
  .search-input::placeholder {
    color: var(--text-faint);
  }
  .search-clear {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--bg-hover);
    color: var(--text-muted);
    flex-shrink: 0;
  }
  .search-clear:hover {
    background: var(--border);
    color: var(--text);
  }
  .regex-badge {
    font-size: 9px;
    font-family: var(--font-mono);
    color: var(--purge);
    background: var(--purge-bg);
    padding: 1px 5px;
    border-radius: 2px;
    flex-shrink: 0;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    font-weight: 600;
  }

  /* ── Source chips ── */
  .source-chips {
    display: flex;
    gap: 3px;
    flex-shrink: 0;
  }
  .source-chip {
    font-size: 10px;
    font-family: var(--font-mono);
    font-weight: 500;
    padding: 3px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-inset);
    color: var(--text-muted);
    border: 1px solid var(--border-subtle);
    transition: all var(--transition);
  }
  .source-chip:hover {
    background: var(--bg-hover);
    color: var(--text-secondary);
  }
  .source-chip.active {
    background: var(--accent-glow);
    color: var(--accent-text);
    border-color: var(--accent);
  }
  .source-chip.chip-snap.active {
    background: var(--snap-bg);
    color: var(--snap);
    border-color: var(--snap);
  }

  /* ── Main Layout ── */
  .main-content {
    display: flex;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
  .left-panel {
    width: 320px;
    min-width: 220px;
    display: flex;
    flex-direction: column;
    background: var(--bg-surface);
    border-right: 1px solid var(--border);
  }
  .right-panel {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: var(--bg-base);
  }

  /* ── Loading ── */
  .loading-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    height: 100%;
    color: var(--text-muted);
    font-size: 12px;
  }
  .loading-spinner {
    width: 20px;
    height: 20px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.6s linear infinite;
  }
</style>
