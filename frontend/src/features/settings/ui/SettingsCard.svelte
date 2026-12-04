<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '../../../components/Icon.svelte';
  let {
    title,
    icon,
    children,
    id,
    description,
    actions,
  }: {
    title: string;
    icon?: string;
    children: Snippet;
    id?: string;
    description?: string;
    actions?: Snippet;
  } = $props();

  const CARD_CLASSES =
    'min-w-0 max-w-none m-0 p-5 max-[600px]:p-4 bg-[var(--surface)] border border-solid border-[var(--border-subtle)] rounded-[10px]';
  const HEADING_CLASSES = 'flex items-center gap-2.5 mb-4';
  const TITLE_CLASSES = 'flex-1 m-0 text-[length:0.95rem] font-semibold';
  const DESCRIPTION_CLASSES = '[margin:-4px_0_16px]';
</script>

<section class={`settings-card ${CARD_CLASSES}`} {id}>
  <div class={HEADING_CLASSES}>
    {#if icon}<Icon name={icon} size={20} />{/if}
    <h3 class={TITLE_CLASSES}>{title}</h3>
    {@render actions?.()}
  </div>
  {#if description}<p class={`settings-card-description ${DESCRIPTION_CLASSES}`}>
      {description}
    </p>{/if}
  {@render children()}
</section>
