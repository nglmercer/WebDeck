<script lang="ts">
  import { useTranslations, common } from '../lib/i18n';
  const t = useTranslations();

  import { id } from '../lib/id';
  let {
    label,
    value,
    min,
    max,
    step = 1,
    onchange,
    controls = false,
    unit = '',
    onvalidity = () => {},
  }: {
    label: string;
    value: number;
    min: number;
    max: number;
    step?: number;
    onchange: (value: number) => void;
    controls?: boolean;
    unit?: string;
    onvalidity?: (valid: boolean) => void;
  } = $props();
  const errorId = `number-${id()}`;
  let error = $state(false);

  const FIELD_CLASSES = 'min-w-0';
  const LABEL_CLASSES = 'flex-row items-baseline gap-1';
  const UNIT_CLASSES = 'ml-1 text-[var(--text-muted)]';
  const WITH_CONTROLS_CLASSES =
    'flex overflow-hidden rounded-[7px] border border-solid border-[var(--border-subtle)] bg-[var(--canvas)] focus-within:[outline:2px_solid_var(--accent)] focus-within:[outline-offset:2px]';
  const CONTROL_INPUT_CLASSES =
    'min-w-0 rounded-none border-0 px-0.5 py-2 text-center [appearance:textfield] [-moz-appearance:textfield] focus-visible:[outline-offset:-3px]';
  const CONTROL_BUTTON_CLASSES =
    'min-h-11 min-w-9 flex-[0_0_36px] rounded-none border-0 bg-transparent p-2 hover:bg-[var(--surface-hover)] focus-visible:[outline-offset:-3px]';
  const ERROR_CLASSES = 'm-0 text-[length:0.85rem] text-[var(--error-text)]';
</script>

<div class={`number-field ${FIELD_CLASSES}`}>
  <label class={LABEL_CLASSES} for={errorId + '-input'}
    >{label}{#if unit}<span class={`unit ${UNIT_CLASSES}`}>{unit}</span>{/if}</label
  >
  <div
    class={`number-input ${controls ? WITH_CONTROLS_CLASSES : ''}`}
    class:with-controls={controls}
  >
    {#if controls}<button
        class={CONTROL_BUTTON_CLASSES}
        type="button"
        aria-label={t('editor.decreaseValue', { label })}
        disabled={value <= min}
        onclick={() => {
          error = false;
          onvalidity(true);
          onchange(Math.max(min, value - step));
        }}>−</button
      >{/if}
    <input
      class={controls ? CONTROL_INPUT_CLASSES : ''}
      id={errorId + '-input'}
      type="number"
      {value}
      {min}
      {max}
      {step}
      required
      aria-invalid={error}
      aria-describedby={error ? errorId : undefined}
      oninput={(event) => {
        const input = event.currentTarget;
        error = !Number.isFinite(input.valueAsNumber) || !input.checkValidity();
        onvalidity(!error);
        if (!error) onchange(input.valueAsNumber);
      }}
    />
    {#if controls}<button
        class={CONTROL_BUTTON_CLASSES}
        type="button"
        aria-label={t('editor.increaseValue', { label })}
        disabled={value >= max}
        onclick={() => {
          error = false;
          onvalidity(true);
          onchange(Math.min(max, value + step));
        }}>+</button
      >{/if}
  </div>
</div>
{#if error}<p id={errorId} class={`field-error ${ERROR_CLASSES}`}>
    {t(common.numberBounds, { min, max })}
  </p>{/if}
