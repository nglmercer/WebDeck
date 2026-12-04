<script lang="ts">
  import { useTranslations, common } from '../../lib/i18n';
  const t = useTranslations();

  import type { Editor } from '../editor/editor.svelte';
  import { appearanceBounds, appearanceOf } from '../editor/appearance';
  import { appearanceNumber } from '../deck/deck';
  import { upload } from '../../lib/api/client';
  import SettingsCard from './ui/SettingsCard.svelte';
  import ChoiceField from './ui/ChoiceField.svelte';
  import FileField from './ui/FileField.svelte';
  import SwitchField from '../../components/SwitchField.svelte';
  import Icon from '../../components/Icon.svelte';
  import { tileColors } from '../editor/appearance';
  import NumberField from '../../components/NumberField.svelte';
  let {
    editor,
    languages,
    assets,
    attempt,
    assetUrls = {},
  }: {
    editor: Editor;
    languages: string[];
    assets: () => Promise<void>;
    attempt: (work: () => Promise<void>) => Promise<void>;
    assetUrls?: Record<string, string>;
  } = $props();
  const appearance = $derived(appearanceOf(editor.draft.layout));
  const properties = [
    ['button_height', 'settings.buttonHeight', 140],
    ['gap', 'settings.gap', 10],
    ['radius', 'settings.cornerRadius', 8],
    ['icon_size', 'editor.iconSize', 42],
  ] as const;
  async function uploadBackground(event: Event, theme = false) {
    const file = (event.target as HTMLInputElement).files?.[0];
    if (!file) return;
    const source = await upload(file);
    if (source.type === 'asset') {
      editor.addAsset(theme ? 'themes' : 'backgrounds', source.id);
      await assets();
    }
  }
  function languageLabel(code: string) {
    try {
      return (
        new Intl.DisplayNames([code.replace('_', '-')], { type: 'language' }).of(
          code.split('_')[0]!,
        ) ?? code
      );
    } catch {
      return code;
    }
  }
</script>

<div id="settings-appearance" class="settings-page flex min-w-0 flex-col gap-5">
  <div class="settings-page-heading">
    <h2
      class="m-0 text-[length:1.35rem] font-semibold tracking-[-0.02em] max-[800px]:text-[length:1.2rem]"
    >
      {t('editor.appearance')}
    </h2>
    <p class="mb-0 mt-2">{t('settings.appearanceDescription')}</p>
  </div>
  <div class="appearance-layout grid grid-cols-2 gap-5 max-[1000px]:grid-cols-1">
    <div class="settings-stack flex min-w-0 flex-col gap-5">
      <SettingsCard id="guide-layout" title={t('settings.layout')} icon="grid">
        <div
          class="settings-fields two-columns grid min-w-0 grid-cols-2 gap-x-4 max-[480px]:grid-cols-1 max-[480px]:has-[.number-field]:grid-cols-2 max-[480px]:has-[.number-field]:gap-x-2.5"
        >
          <NumberField
            controls
            label={t('settings.columns')}
            value={editor.draft.layout.columns}
            min={1}
            max={128}
            onchange={(value) => editor.setDimensions('columns', value)}
          />
          <NumberField
            controls
            label={t('settings.rows')}
            value={editor.draft.layout.rows}
            min={1}
            max={128}
            onchange={(value) => editor.setDimensions('rows', value)}
          />
        </div>
      </SettingsCard>
      <SettingsCard id="guide-button-style" title={t('settings.buttonStyle')} icon="settings">
        <div
          class="settings-fields two-columns grid min-w-0 grid-cols-2 gap-x-4 max-[480px]:grid-cols-1 max-[480px]:has-[.number-field]:grid-cols-2 max-[480px]:has-[.number-field]:gap-x-2.5"
        >
          {#each properties as [key, label, fallback]}<NumberField
              controls
              unit="px"
              label={t(label)}
              value={appearanceNumber(
                appearance[key],
                fallback,
                appearanceBounds[key][0],
                appearanceBounds[key][1],
              )}
              min={appearanceBounds[key][0]}
              max={appearanceBounds[key][1]}
              onchange={(value) => editor.updateAppearance(key, value)}
            />{/each}
        </div>
        <SwitchField
          label={t('settings.showButtonLabels')}
          checked={appearance.show_labels !== false}
          onchange={(value) => editor.updateAppearance('show_labels', value)}
        />
      </SettingsCard>
    </div>
    <div class="settings-stack flex min-w-0 flex-col gap-5">
      <SettingsCard id="guide-appearance-preview" title={t('settings.preview')} icon="monitor">
        <div
          class="appearance-preview grid grid-cols-4 gap-x-2.5 gap-y-3.5 border border-solid border-[var(--border-subtle)] rounded-lg bg-[var(--canvas)] bg-cover p-3.5"
          aria-hidden="true"
          style:background-image={editor.draft.layout.backgrounds[0] &&
          assetUrls[editor.draft.layout.backgrounds[0]]
            ? `url("${assetUrls[editor.draft.layout.backgrounds[0]]}")`
            : undefined}
        >
          {#each (editor.draft.layout.folders[0]?.buttons ?? []).slice(0, 8) as button}
            <div class="preview-cell min-w-0 text-center">
              <div
                class="preview-tile flex aspect-square min-h-11 items-center justify-center"
                style:background={button.color}
                style:color={tileColors(button.color).foreground}
                style:border-radius={`${Math.min(28, appearanceNumber(appearance.radius, 8, 0, 100))}px`}
              >
                {#if button.icon.startsWith('asset:') && assetUrls[button.icon.slice(6)]}<img
                    class="h-[55%] w-[55%] object-contain"
                    src={assetUrls[button.icon.slice(6)]}
                    alt=""
                  />{:else}<Icon
                    name={button.icon}
                    size={Math.min(42, appearanceNumber(appearance.icon_size, 42, 0, 200))}
                  />{/if}
              </div>
              {#if appearance.show_labels !== false}<span
                  class="mt-1.5 block [overflow-wrap:anywhere] text-[length:0.65rem] leading-[1.4] text-[var(--text-muted)]"
                  >{button.label}</span
                >{/if}
            </div>
          {/each}
        </div>
      </SettingsCard>
      <SettingsCard id="guide-language" title={t('settings.language')}>
        <ChoiceField
          hideLabel
          label={t('settings.language')}
          value={editor.draft.settings.language}
          options={languages.map((value) => ({ value, label: languageLabel(value) }))}
          onchange={(value) => {
            editor.draft.settings.language = value;
            editor.change();
          }}
        />
      </SettingsCard>
    </div>
  </div>
  <SettingsCard id="guide-theme-files" title={t('editor.files')} icon="image">
    <div
      class="settings-fields two-columns grid min-w-0 grid-cols-2 gap-x-4 max-[480px]:grid-cols-1 max-[480px]:has-[.number-field]:grid-cols-2 max-[480px]:has-[.number-field]:gap-x-2.5"
    >
      {#each ['backgrounds', 'themes'] as assetType}{@const key = assetType as
          'backgrounds' | 'themes'}
        <div>
          <FileField
            label={t(key === 'themes' ? 'settings.uploadATheme' : 'settings.uploadABackground')}
            accept={key === 'themes' ? '.css' : 'image/*'}
            onchange={(event) => void attempt(() => uploadBackground(event, key === 'themes'))}
          />
          {#each editor.draft.layout[key] as asset}<div
              class="settings-file-item my-2 flex min-w-0 items-center gap-2"
            >
              <span
                class="min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-[length:0.75rem] text-[var(--text-muted)]"
                title={asset}>{asset}</span
              ><button
                onclick={() => {
                  editor.removeAsset(key, asset);
                  void assets();
                }}>{t(common.remove)}</button
              >
            </div>{/each}
        </div>{/each}
    </div>
  </SettingsCard>
</div>
