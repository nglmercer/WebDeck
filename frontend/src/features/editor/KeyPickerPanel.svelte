<script lang="ts">
  import SwitchField from '../../components/SwitchField.svelte';
  import type { TranslationKey } from '../../lib/translations';
  import FilterSelect from '../../components/FilterSelect.svelte';
  import { id } from '../../lib/id';
  import { useTranslations } from '../../lib/i18n';
  import type { KeyboardCapabilities } from '../../lib/contracts';
  import {
    keyLabel,
    keyStatusMessage,
    keyUnavailable,
    keys,
    modifiers,
    normalizeKey,
    platformSupport,
    selectPrimaryKey,
    toggleModifier,
    validatePickerChordForHost,
  } from './keys';

  const t = useTranslations();
  const selectionId = `selection-${id()}`;
  let {
    candidate,
    guideStep,
    onCandidateChange,
    advanced,
    onAdvancedChange,
    capabilities,
  }: {
    candidate: string[];
    guideStep?: string | undefined;
    onCandidateChange: (keys: string[]) => void;
    advanced: boolean;
    onAdvancedChange: (advanced: boolean) => void;
    capabilities: KeyboardCapabilities | undefined;
  } = $props();

  let category = $state('function');
  let search = $state('');
  $effect(() => {
    if (guideStep === 'keys') {
      search = '';
      category = 'function';
    }
  });
  const categoryMessages: Record<string, TranslationKey> = {
    function: 'keyboard.functionKeys',
    characters: 'keyboard.lettersNumbers',
    navigation: 'keyboard.navigation',
    system: 'keyboard.editingSpecial',
    numpad: 'keyboard.numpad',
    media: 'common.media',
    hardware: 'keyboard.hardware',
  };
  const categories = [
    ...new Set(keys.map((key) => key.category).filter((group) => group !== 'modifiers')),
  ];
  const visible = $derived(
    keys.filter((key) => {
      if (key.category === 'modifiers') return false;
      const matchesCategory = category === 'all' || key.category === category;
      const query = search.trim().toLowerCase();
      const matchesSearch =
        !query ||
        `${key.label} ${key.id} ${key.category} ${key.aliases.join(' ')}`
          .toLowerCase()
          .includes(query);
      return matchesCategory && matchesSearch;
    }),
  );
  const hasUnavailableVisible = $derived(
    visible.some((key) => keyUnavailable(key.id, capabilities)),
  );
  const validationMessage = $derived(validatePickerChordForHost(candidate, advanced, capabilities));
  const hasPrimaryKey = $derived(
    candidate.some((key) => !modifiers.includes(normalizeKey(key) as (typeof modifiers)[number])),
  );

  function selected(id: string): boolean {
    return candidate.some((key) => normalizeKey(key) === id);
  }

  function removeAt(index: number) {
    onCandidateChange(candidate.filter((_, itemIndex) => itemIndex !== index));
  }

  function moveGridFocus(event: KeyboardEvent) {
    if (!(event.currentTarget instanceof HTMLButtonElement)) return;
    if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return;
    const grid = event.currentTarget.closest('.key-grid');
    if (!(grid instanceof HTMLDivElement)) return;
    const buttons = [...grid.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
    const index = buttons.indexOf(event.currentTarget);
    if (index < 0) return;
    const columns = Math.max(
      1,
      window.getComputedStyle(grid).gridTemplateColumns.split(' ').filter(Boolean).length,
    );
    const delta =
      event.key === 'ArrowLeft'
        ? -1
        : event.key === 'ArrowRight'
          ? 1
          : event.key === 'ArrowUp'
            ? -columns
            : columns;
    const next = Math.max(0, Math.min(buttons.length - 1, index + delta));
    if (next !== index) {
      event.preventDefault();
      buttons[next]?.focus();
    }
  }
</script>

<div class="picker-fields">
  <section class="selection" aria-labelledby={selectionId}>
    <div class="selection-heading">
      <h3 id={selectionId}>{t('keyboard.shortcut')}</h3>
      <button
        type="button"
        class="clear"
        disabled={!candidate.length}
        onclick={() => onCandidateChange([])}>{t('keyboard.clearSelection')}</button
      >
    </div>
    {#if candidate.length}
      <div class="chips" aria-label={t('keyboard.selectedKeys')}>
        {#each candidate as key, index (`${key}-${index}`)}
          <button
            type="button"
            class="chip"
            aria-label={t('keyboard.remove', { key: keyLabel(key) })}
            onclick={() => removeAt(index)}
            >{keyLabel(key)} <span aria-hidden="true">×</span></button
          >
          {#if index < candidate.length - 1}<span class="plus" aria-hidden="true">+</span>{/if}
        {/each}
      </div>
    {:else}<p class="empty-selection">{t('keyboard.chooseOne')}</p>{/if}
  </section>

  <fieldset class="modifiers">
    <legend>{t('keyboard.modifiers')}</legend>
    <div class="modifier-buttons">
      {#each modifiers as modifier (modifier)}<button
          type="button"
          aria-pressed={selected(modifier)}
          onclick={() => onCandidateChange(toggleModifier(candidate, modifier))}
          >{keyLabel(modifier)}</button
        >{/each}
    </div>
  </fieldset>

  <div class="filters">
    <label class="search"
      ><span class="sr-only">{t('keyboard.searchKeys')}</span>
      <input
        type="search"
        value={search}
        placeholder={t('keyboard.searchKeys')}
        autocomplete="off"
        oninput={(event) => {
          search = event.currentTarget.value;
          if (search.trim()) category = 'all';
        }}
      />
    </label>
    <FilterSelect
      label={t('keyboard.category')}
      value={category}
      hideLabel
      options={[
        { value: 'all', label: t('keyboard.allKeys') },
        ...categories.map((group) => ({ value: group, label: t(categoryMessages[group]!) })),
      ]}
      onchange={(value) => (category = value)}
    />
  </div>

  {#if visible.length}
    <div class="key-grid" role="group" aria-label={t('keyboard.choosePrimaryKey')}>
      {#each visible as key (key.id)}
        {@const unavailable = keyUnavailable(key.id, capabilities)}
        {@const support = platformSupport(key.id, capabilities?.platform)}
        {@const label = key.id === 'fn' ? 'Fn' : key.label}
        <button
          type="button"
          aria-pressed={selected(key.id)}
          aria-label={label}
          title={unavailable ? t(keyStatusMessage(key.id, capabilities)) : undefined}
          aria-describedby={unavailable ? `${selectionId}-unavailable` : undefined}
          disabled={unavailable}
          data-support={support}
          onkeydown={moveGridFocus}
          onclick={() => onCandidateChange(selectPrimaryKey(candidate, key.id, advanced))}
          >{label}</button
        >
      {/each}
    </div>
  {:else}<p class="no-results" role="status">{t('keyboard.noResults')}</p>{/if}

  <div class="advanced">
    <SwitchField
      label={t('keyboard.multipleKeys')}
      checked={advanced}
      onchange={onAdvancedChange}
    />
    {#if advanced}<p>{t('keyboard.simultaneousHint')}</p>{/if}
  </div>
  {#if hasUnavailableVisible}<p id={`${selectionId}-unavailable`} class="help">
      {t('keyboard.unavailableHint')}
    </p>{/if}
  {#if candidate.length && !hasPrimaryKey}<p class="help" role="status">
      {t('keyboard.selectPrimary')}
    </p>
  {:else if candidate.length && validationMessage}<p class="help" role="alert">
      {t(validationMessage)}
    </p>{/if}
</div>
