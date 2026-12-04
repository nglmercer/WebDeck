<script lang="ts" generics="T extends string | number">
  import { id } from '../../../lib/id';
  let {
    label,
    value,
    options,
    onchange,
    hideLabel = false,
  }: {
    label: string;
    value: T;
    options: readonly { value: T; label: string; description?: string }[];
    onchange: (value: T) => void;
    hideLabel?: boolean;
  } = $props();
  const name = `choice-${id()}`;

  const FIELDSET_CLASSES = 'min-w-0 border-0 p-0 my-4 mx-0';
  const LEGEND_CLASSES = 'mb-2 text-[length:0.8rem] text-[var(--text-muted)]';
  const CHOICES_CLASSES = 'flex flex-wrap gap-2';
  const LABEL_CLASSES =
    'cursor-pointer flex flex-row items-center [flex:1_1_110px] gap-2 m-0 min-h-11 rounded-[7px] border border-solid px-3 py-2.5 hover:border-[var(--border)] focus-within:[outline:2px_solid_var(--accent)] focus-within:[outline-offset:2px]';
  const UNCHOSEN_CLASSES =
    'border-[var(--border-subtle)] bg-[var(--canvas)] text-[var(--text-muted)]';
  const CHOSEN_CLASSES = 'border-[var(--text-muted)] bg-[var(--surface-raised)] text-[var(--text)]';
  const RADIO_CLASSES =
    'appearance-none [flex:0_0_14px] h-[14px] w-[14px] min-h-0 rounded-full border border-solid border-[var(--text-muted)] bg-transparent p-0 m-0 checked:bg-[var(--text)] checked:border-4 checked:border-[var(--surface-raised)] checked:[outline:1px_solid_var(--text-muted)]';
  const TITLE_CLASSES = 'text-[length:0.8rem] font-medium';
  const DESCRIPTION_CLASSES = 'block mt-1 text-[length:0.75rem] leading-normal';
</script>

<fieldset class={`choice-field ${FIELDSET_CLASSES}`}>
  <legend class={LEGEND_CLASSES} class:sr-only={hideLabel}>{label}</legend>
  <div class={CHOICES_CLASSES}>
    {#each options as option}<label
        class={`${LABEL_CLASSES} ${value === option.value ? CHOSEN_CLASSES : UNCHOSEN_CLASSES}`}
      >
        <input
          class={RADIO_CLASSES}
          type="radio"
          {name}
          value={option.value}
          checked={value === option.value}
          onchange={() => onchange(option.value)}
        />
        <span
          ><strong class={TITLE_CLASSES}>{option.label}</strong>{#if option.description}<small
              class={DESCRIPTION_CLASSES}>{option.description}</small
            >{/if}</span
        >
      </label>{/each}
  </div>
</fieldset>
