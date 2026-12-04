<script lang="ts">
  import SwitchField from '../../components/SwitchField.svelte';
  import FilePicker from '../../components/FilePicker.svelte';
  import { useTranslations } from '../../lib/i18n';
  const t = useTranslations();
  let {
    guideSource,
    imageUrl = $bindable(''),
    imagePath = $bindable(''),
    liveImage = $bindable(false),
    busy,
    filename = '',
    metadata = '',
    preview,
    upload,
    importUrl,
    importLocal,
    chooseLocal,
  }: {
    imageUrl: string;
    guideSource?: 'url' | 'local' | null | undefined;
    imagePath: string;
    liveImage: boolean;
    busy: boolean;
    filename?: string;
    metadata?: string;
    preview?: string | undefined;
    upload: (file: File) => Promise<void>;
    importUrl: () => void;
    importLocal: () => void;
    chooseLocal: () => void;
  } = $props();
  let source = $state<'url' | 'local' | null>(null);
  $effect(() => {
    if (guideSource !== undefined) source = guideSource;
  });
</script>

<div class="image-sources">
  <FilePicker
    label={t('editor.visualImage')}
    accept=".png,.jpg,.jpeg,.webp,.gif,.svg"
    {filename}
    {metadata}
    {preview}
    {busy}
    onselect={upload}
  />
  <div class="source-actions">
    <button
      type="button"
      class="text-button"
      disabled={busy}
      aria-expanded={source === 'local'}
      onclick={() => (source = source === 'local' ? null : 'local')}>{t('common.localFile')}</button
    >
    <button
      type="button"
      class="text-button"
      aria-expanded={source === 'url'}
      disabled={busy}
      onclick={() => (source = source === 'url' ? null : 'url')}
      >{t('images.imageImportUrl')}</button
    >
  </div>
  {#if source === 'url'}
    <div class="url-source">
      <label>{t('images.imageUrl')}<input type="url" bind:value={imageUrl} disabled={busy} /></label
      >
      <SwitchField label={t('images.liveImage')} bind:checked={liveImage} disabled={busy} />
      <button type="button" class="primary" disabled={busy || !imageUrl.trim()} onclick={importUrl}
        >{t('images.importImageUrl')}</button
      >
    </div>
  {:else if source === 'local'}
    <div class="url-source">
      <label>{t('images.localImagePath')}<input bind:value={imagePath} disabled={busy} /></label>
      <div class="local-actions">
        <button type="button" disabled={busy} onclick={chooseLocal}
          >{t('images.chooseLocalImage')}</button
        ><button
          type="button"
          class="primary"
          disabled={busy || !imagePath.trim()}
          onclick={importLocal}>{t('editor.importLocalImage')}</button
        >
      </div>
    </div>
  {/if}
</div>
