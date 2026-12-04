<script lang="ts">
  import Icon from '../../../components/Icon.svelte';
  import { useTranslations } from '../../../lib/i18n';
  const t = useTranslations();
  let {
    label,
    accept,
    onchange,
  }: { label: string; accept: string; onchange: (event: Event) => void } = $props();
  let filename = $state('');

  const FIELD_CLASSES =
    'relative cursor-pointer flex flex-row items-center gap-3 my-3 min-h-[76px] p-4 border border-solid border-[var(--border-subtle)] rounded-lg bg-[var(--canvas)] hover:border-[var(--border)] focus-within:[outline:2px_solid_var(--accent)] focus-within:[outline-offset:2px]';
  const COPY_CLASSES = 'min-w-0 flex-1';
  const TITLE_CLASSES = 'block text-[length:0.85rem] font-medium text-[var(--text)]';
  const DETAIL_CLASSES = 'block [overflow-wrap:anywhere] mt-[5px] text-[length:0.75rem]';
  const ACTION_CLASSES =
    'border border-solid border-[var(--border)] rounded-md px-3 py-2.5 text-[length:0.75rem] text-[var(--text)] max-[480px]:hidden';
</script>

<label class={`file-field ${FIELD_CLASSES}`}
  ><Icon name="image" size={24} /><span class={COPY_CLASSES}
    ><strong class={TITLE_CLASSES}>{label}</strong><small class={DETAIL_CLASSES}
      >{filename || t('editor.chooseFile')}</small
    ></span
  ><span class={`file-action ${ACTION_CLASSES}`} aria-hidden="true">{t('editor.chooseFile')}</span>
  <input
    class="sr-only"
    type="file"
    aria-label={label}
    {accept}
    onchange={(event) => {
      filename = event.currentTarget.files?.[0]?.name ?? '';
      onchange(event);
    }}
  />
</label>
