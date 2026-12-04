<script lang="ts">
  import type { TranslationKey } from '../../lib/translations';
  import { tutorialActive } from '../learn/tour-state';
  import { onDestroy, onMount, tick } from 'svelte';
  import { useTranslations } from '../../lib/i18n';
  import { request } from '../../lib/api/http';
  import type { KeyboardCapabilities } from '../../lib/contracts';
  import KeyPickerPanel from './KeyPickerPanel.svelte';
  import {
    captureChord,
    isModifier,
    keyLabel,
    keyUnavailable,
    normalizeKey,
    sameKeys,
    validatePickerChordForHost,
  } from './keys';

  const t = useTranslations();
  let {
    value,
    onchange,
    active = true,
    guidePicker,
    guideStep,
    onMobileStep = undefined,
  }: {
    value: string[];
    onchange: (keys: string[]) => void;
    active?: boolean;
    guidePicker?: boolean | undefined;
    guideStep?: string | undefined;
    onMobileStep?: ((open: boolean) => void) | undefined;
  } = $props();

  type RecorderState = 'idle' | 'listening' | 'captured' | 'error';
  type PickerMode = 'popover' | 'step';
  let capabilities = $state<KeyboardCapabilities | undefined>();
  let recorderState = $state<RecorderState>('idle');
  let recorderMessage = $state('');
  let recordingTimer: ReturnType<typeof setTimeout> | undefined;
  let pickerOpen = $state(false);
  let pickerMode = $state<PickerMode>('popover');
  let candidate = $state<string[]>([]);
  let openingKeys: string[] = [];
  let advanced = $state(false);
  let panel = $state<HTMLDivElement>();
  let recordButton = $state<HTMLButtonElement>();
  let chooseButton = $state<HTMLButtonElement>();
  let placementListening = false;
  let focusExitTimer: ReturnType<typeof setTimeout> | undefined;
  let outsidePointerDown = false;
  const panelId = `key-picker-${Math.random().toString(36).slice(2)}`;

  const summary = $derived(value.map(keyLabel).join(' + '));
  const canUseCandidate = $derived(
    !validatePickerChordForHost(candidate, advanced, capabilities) &&
      candidate.some((key) => !isModifier(key)),
  );

  onMount(() => {
    const controller = new AbortController();
    request<KeyboardCapabilities>('keyboard/capabilities', 'KeyboardCapabilities', {
      signal: controller.signal,
    })
      .then((result) => (capabilities = result))
      .catch(() => {});
    return () => controller.abort();
  });

  function clearRecordingTimer() {
    clearTimeout(recordingTimer);
    recordingTimer = undefined;
  }

  function stopRecording() {
    clearRecordingTimer();
    if (recorderState !== 'idle') {
      recorderState = 'idle';
      recorderMessage = '';
    }
  }

  function showRecorderError(messageKey: TranslationKey) {
    clearRecordingTimer();
    recorderState = 'error';
    recorderMessage = t(messageKey);
  }

  function startRecording() {
    if (!active) return;
    if (pickerOpen) closePicker(true);
    clearRecordingTimer();
    recorderMessage = t('keyboard.recordPrompt');
    recorderState = 'listening';
    recordButton?.focus({ preventScroll: true });
    recordingTimer = setTimeout(() => {
      recordingTimer = undefined;
      showRecorderError('keyboard.recordTimeout');
    }, 10000);
  }

  function recorderKeydown(event: KeyboardEvent) {
    if (recorderState !== 'listening') return;
    event.preventDefault();
    event.stopPropagation();
    if (event.isComposing) return;
    if (event.key === 'Escape') {
      stopRecording();
      return;
    }
    if (event.repeat || ['Control', 'Shift', 'Alt', 'Meta'].includes(event.key)) return;
    if (event.key === 'AltGraph' || event.getModifierState?.('AltGraph')) {
      showRecorderError('keyboard.altgraphUnavailable');
      return;
    }
    if (event.code.startsWith('Numpad') && !/^Numpad[0-9]$/.test(event.code)) {
      showRecorderError('keyboard.captureUnavailable');
      return;
    }

    const chord = captureChord(event);
    if (!chord) {
      showRecorderError('keyboard.captureUnavailable');
      return;
    }
    if (chord.some((key) => keyUnavailable(key, capabilities))) {
      showRecorderError('keyboard.captureUnavailable');
      return;
    }
    const error = validatePickerChordForHost(chord, false, capabilities);
    if (error) {
      showRecorderError('keyboard.captureUnavailable');
      return;
    }

    clearRecordingTimer();
    onchange(chord.map((key) => normalizeKey(key)!));
    recorderState = 'captured';
    recorderMessage = t('keyboard.recorded');
  }

  function removePlacementListeners() {
    if (!placementListening) return;
    window.removeEventListener('resize', positionPopover);
    window.removeEventListener('scroll', positionPopover, true);
    document.removeEventListener('pointerdown', noteOutsidePointer, true);
    placementListening = false;
    outsidePointerDown = false;
  }

  function noteOutsidePointer(event: PointerEvent) {
    if (pickerOpen && panel && !panel.contains(event.target as Node)) outsidePointerDown = true;
  }

  function positionPopover() {
    if (!pickerOpen || pickerMode !== 'popover' || !panel || !chooseButton) return;
    const viewportWidth = document.documentElement.clientWidth || window.innerWidth;
    const viewportHeight = document.documentElement.clientHeight || window.innerHeight;
    const margin = 12;
    const width = Math.min(440, viewportWidth - margin * 2);
    panel.style.width = `${width}px`;
    panel.style.maxHeight = `${Math.min(540, viewportHeight * 0.8)}px`;

    const anchor = chooseButton.getBoundingClientRect();
    const bounds = panel.getBoundingClientRect();
    const gap = 8;
    const below = viewportHeight - anchor.bottom - gap - margin;
    const above = anchor.top - gap - margin;
    const placeAbove = bounds.height > below && above > below;
    const top = placeAbove ? anchor.top - bounds.height - gap : anchor.bottom + gap;
    const left = Math.max(margin, Math.min(anchor.left, viewportWidth - width - margin));
    panel.style.left = `${left}px`;
    panel.style.top = `${Math.max(margin, Math.min(top, viewportHeight - bounds.height - margin))}px`;
  }

  function assertPopoverReachable(popover: HTMLDivElement) {
    const rect = popover.getBoundingClientRect();
    if (!rect.width || !rect.height) throw new Error('Popover has no visible bounds.');
    const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
    if (!hit || !popover.contains(hit))
      throw new Error('Popover is not in the active visual layer.');
  }

  function closePicker(restoreFocus: boolean) {
    if (!pickerOpen) return;
    const wasStep = pickerMode === 'step';
    pickerOpen = false;
    clearTimeout(focusExitTimer);
    focusExitTimer = undefined;
    removePlacementListeners();
    if (panel?.matches(':popover-open')) panel.hidePopover();
    candidate = [];
    openingKeys = [];
    if (wasStep) onMobileStep?.(false);
    if (restoreFocus) {
      void tick().then(() => {
        if (chooseButton?.isConnected) chooseButton.focus({ preventScroll: true });
      });
    }
  }

  function popoverToggled(event: ToggleEvent) {
    if (event.newState === 'closed' && pickerOpen && pickerMode === 'popover') closePicker(true);
  }

  function pickerKeydown(event: KeyboardEvent) {
    if (pickerMode === 'step' && event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closePicker(true);
    }
  }

  function queueFocusExit(event: FocusEvent) {
    if (pickerMode !== 'popover' || !pickerOpen) return;
    if (outsidePointerDown) return;
    if (event.relatedTarget instanceof Node && panel?.contains(event.relatedTarget)) return;
    clearTimeout(focusExitTimer);
    focusExitTimer = setTimeout(() => {
      focusExitTimer = undefined;
      if (pickerOpen && panel && !panel.contains(document.activeElement)) closePicker(false);
    }, 0);
  }

  async function openPicker() {
    if (!active || pickerOpen) return;
    stopRecording();
    openingKeys = value.slice();
    candidate = value.slice();
    const primaryCount = value.filter((key) => !isModifier(key)).length;
    advanced = primaryCount > 1;
    const narrow = window.matchMedia?.('(max-width: 640px)').matches ?? window.innerWidth <= 640;
    const popoverAvailable = typeof HTMLElement.prototype.showPopover === 'function';
    pickerMode = narrow || !popoverAvailable || $tutorialActive ? 'step' : 'popover';
    pickerOpen = true;
    if (pickerMode === 'step') onMobileStep?.(true);
    await tick();
    const pickerPanel = panel;
    if (!pickerPanel) {
      closePicker(true);
      return;
    }

    if (pickerMode === 'popover') {
      try {
        pickerPanel.showPopover();
        positionPopover();
        assertPopoverReachable(pickerPanel);
        window.addEventListener('resize', positionPopover);
        window.addEventListener('scroll', positionPopover, true);
        document.addEventListener('pointerdown', noteOutsidePointer, true);
        outsidePointerDown = false;
        placementListening = true;
      } catch {
        if (pickerPanel.matches(':popover-open')) pickerPanel.hidePopover();
        removePlacementListeners();
        pickerMode = 'step';
        onMobileStep?.(true);
        await tick();
      }
    }
    panel?.querySelector<HTMLInputElement>('input[type="search"]')?.focus({ preventScroll: true });
  }

  function useCandidate() {
    if (!canUseCandidate || !pickerOpen) return;
    if (!sameKeys(candidate, openingKeys)) onchange(candidate.map((key) => normalizeKey(key)!));
    closePicker(true);
  }

  function reconcilePicker() {
    if (pickerOpen && !sameKeys(value, openingKeys)) closePicker(true);
  }

  $effect(() => {
    const enabled = active;
    const currentValue = value;
    if (!enabled) {
      stopRecording();
      if (pickerOpen) closePicker(true);
    } else if (pickerOpen && !sameKeys(currentValue, openingKeys)) {
      reconcilePicker();
    }
  });

  $effect(() => {
    if (guidePicker === undefined) return;
    if (guidePicker && active && !pickerOpen) void openPicker();
    else if (!guidePicker && pickerOpen) closePicker(false);
  });
  onDestroy(() => {
    clearRecordingTimer();
    clearTimeout(focusExitTimer);
    removePlacementListeners();
    if (panel?.matches(':popover-open')) panel.hidePopover();
  });
</script>

<section class="key-selector" aria-label={t('keyboard.shortcut')}>
  <div class="selector-base" hidden={pickerOpen && pickerMode === 'step'}>
    <div
      class="shortcut-preview"
      aria-label={`${t('keyboard.shortcut')}: ${summary || t('keyboard.noShortcut')}`}
    >
      <span>{t('keyboard.shortcut')}</span>
      <output>{summary || t('keyboard.noShortcut')}</output>
    </div>

    <div class="selector-controls">
      <button
        bind:this={recordButton}
        type="button"
        class="record"
        title={t('keyboard.captureLimits')}
        aria-pressed={recorderState === 'listening'}
        onclick={startRecording}
        onkeydown={recorderKeydown}
        onblur={() => {
          if (recorderState === 'listening') stopRecording();
        }}
        >{recorderState === 'listening'
          ? t('keyboard.recording')
          : t('keyboard.recordShortcut')}</button
      >
      <button
        bind:this={chooseButton}
        type="button"
        aria-haspopup={pickerOpen && pickerMode === 'popover' ? 'dialog' : undefined}
        aria-expanded={pickerOpen}
        aria-controls={panelId}
        onclick={openPicker}>{t('keyboard.chooseKeys')}</button
      >
    </div>

    {#if capabilities?.availability === 'unsupported'}<p class="host-status" role="status">
        {t('keyboard.hostUnsupported')}
      </p>{/if}
    <p class="recorder-status" aria-live="polite" aria-atomic="true">{recorderMessage}</p>
  </div>

  {#if pickerOpen}
    <div
      bind:this={panel}
      id={panelId}
      class:picker-step={pickerMode === 'step'}
      class="picker"
      popover={pickerMode === 'popover' ? 'auto' : undefined}
      role={pickerMode === 'popover' ? 'dialog' : 'region'}
      aria-label={t('keyboard.chooseKeys')}
      ontoggle={popoverToggled}
      onfocusout={queueFocusExit}
      onkeydown={pickerKeydown}
    >
      <div class="picker-content">
        <KeyPickerPanel
          {candidate}
          {guideStep}
          onCandidateChange={(next) => (candidate = next)}
          {advanced}
          onAdvancedChange={(next) => (advanced = next)}
          {capabilities}
        />
      </div>
      <div class="picker-actions">
        <button type="button" onclick={() => closePicker(true)}>{t('common.cancel')}</button>
        <button type="button" class="use" disabled={!canUseCandidate} onclick={useCandidate}
          >{t('keyboard.useShortcut')}</button
        >
      </div>
    </div>
  {/if}
</section>
