<script lang="ts">
  import type { Snippet } from 'svelte';
  import { modal } from '../lib/modal';
  let {
    label,
    close,
    children,
    width = '340px',
    nonModal = false,
  }: {
    label: string;
    close: () => void;
    children: Snippet;
    width?: string;
    nonModal?: boolean;
  } = $props();
  const MODAL_CLASSES =
    'fixed inset-0 [margin:auto] flex h-max max-h-[90dvh] w-[min(var(--modal-width),calc(100%_-_32px))] flex-col gap-2.5 overflow-auto rounded-lg border border-solid border-[#ffffff25] bg-[var(--surface)] p-5 [box-shadow:var(--shadow-dialog)] backdrop:bg-[#0009]';
</script>

<dialog
  use:modal={{ modal: !nonModal }}
  class={`deck-menu ${MODAL_CLASSES}`}
  class:z-[24]={nonModal}
  onkeydown={(event) => {
    if (nonModal && event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  }}
  style:--modal-width={width}
  aria-label={label}
  oncancel={(event) => {
    event.preventDefault();
    close();
  }}
>
  {@render children()}
</dialog>

<style>
  .deck-menu :global(p) {
    font-size: 0.8rem;
    color: var(--text-muted);
    line-height: 1.5;
  }
</style>
