<script lang="ts">
  import type { GuideId } from './guides';
  import { useGuideHelp } from './context';
  import { useTranslations } from '../../lib/i18n';
  import { tutorialActive } from './tour-state';
  const open = useGuideHelp();
  const t = useTranslations();
  let { guide, label }: { guide: GuideId; label: string } = $props();

  const BUTTON_CLASSES =
    'grid h-11 min-h-11 w-11 min-w-11 place-items-center rounded-full border border-solid border-[var(--border)] bg-transparent p-[5px] text-[length:0.85rem] font-semibold text-[var(--text-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]';
</script>

{#if open && !$tutorialActive}<button
    type="button"
    class={`guide-button ${BUTTON_CLASSES}`}
    aria-label={t('guides.library.contextHelp', { topic: label })}
    title={t('guides.library.contextHelp', { topic: label })}
    onclick={() => open?.(guide)}><span aria-hidden="true">?</span></button
  >{/if}
