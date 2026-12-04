<script lang="ts">
  import Icon from './Icon.svelte';
  import { useTranslations } from '../lib/i18n';
  const t = useTranslations();
  let {
    label,
    hideLabel = false,
    accept = '',
    maxSize = 16 * 1024 * 1024,
    filename = '',
    metadata = '',
    preview,
    icon = 'image',
    busy = false,
    onselect,
  }: {
    label: string;
    hideLabel?: boolean;
    accept?: string;
    maxSize?: number;
    filename?: string;
    metadata?: string;
    preview?: string | undefined;
    icon?: string;
    busy?: boolean;
    onselect: (file: File) => void | Promise<void>;
  } = $props();
  let input: HTMLInputElement;
  let dragging = $state(false);
  let error = $state('');
  let pending = $state(false);
  const disabled = $derived(busy || pending);
  async function choose(files: FileList | null) {
    if (disabled || !files?.length) return;
    error = '';
    if (files.length !== 1) {
      error = t('files.one');
      return;
    }
    const file = files[0]!;
    const matches =
      !accept.trim() ||
      accept.split(',').some((item) => {
        const rule = item.trim();
        return rule.startsWith('.')
          ? file.name.toLowerCase().endsWith(rule.toLowerCase())
          : rule.endsWith('/*')
            ? file.type.startsWith(rule.slice(0, -1))
            : file.type === rule;
      });
    if (!matches) {
      error = t('files.type');
      return;
    }
    if (file.size > maxSize) {
      error = t('forms.source.tooLarge', {
        size: maxSize >= 1024 * 1024 ? `${maxSize / 1024 / 1024} MB` : `${maxSize / 1024} KB`,
      });
      return;
    }
    pending = true;
    try {
      await onselect(file);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      pending = false;
    }
  }
</script>

<div class="file-picker">
  <span class="label" class:sr-only={hideLabel}>{label}</span>
  <div
    class="drop-area"
    class:dragging
    class:busy={disabled}
    role="group"
    aria-label={label}
    aria-busy={disabled}
    ondragover={(event) => {
      event.preventDefault();
      if (!disabled) dragging = true;
    }}
    ondragleave={(event) => {
      if (!event.currentTarget.contains(event.relatedTarget as Node | null)) dragging = false;
    }}
    ondrop={(event) => {
      event.preventDefault();
      dragging = false;
      void choose(event.dataTransfer?.files ?? null);
    }}
  >
    <span class="file-visual"
      >{#if preview}<img src={preview} alt="" />{:else}<Icon name={icon} size={30} />{/if}</span
    >
    <span class="file-copy"
      ><strong title={filename || undefined}
        >{disabled ? t('files.loading') : filename || t('files.drop')}</strong
      >{#if metadata}<small>{metadata}</small>{/if}</span
    >
    <button type="button" {disabled} onclick={() => input.click()}
      >{t(filename ? 'files.change' : 'editor.chooseFile')}</button
    >
    <input
      bind:this={input}
      class="sr-only"
      tabindex="-1"
      type="file"
      {accept}
      {disabled}
      aria-label={label}
      onchange={(event) => {
        void choose(event.currentTarget.files);
        event.currentTarget.value = '';
      }}
    />
  </div>
  {#if error}<p role="alert">{t.message(error)}</p>{/if}
</div>
