<script lang="ts">
  import type { PackageInfo, PackageSource } from "./types";
  import PackageRow from "./PackageRow.svelte";

  interface Props {
    packages: PackageInfo[];
    selectedName: string;
    onselect: (name: string, source: PackageSource) => void;
  }

  let { packages, selectedName, onselect }: Props = $props();
</script>

<div class="list-container">
  {#each packages as pkg (pkg.name + pkg.source)}
    <PackageRow
      {pkg}
      selected={pkg.name === selectedName}
      onclick={() => onselect(pkg.name, pkg.source)}
    />
  {/each}
  {#if packages.length === 0}
    <div class="empty">No packages found</div>
  {/if}
</div>

<style>
  .list-container {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
  }
  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    font-size: 12px;
    color: var(--text-faint);
    user-select: none;
  }
</style>
