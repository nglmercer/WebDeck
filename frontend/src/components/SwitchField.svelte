<script lang="ts">
  import { id } from '../lib/id';
  const uid = `switch-${id()}`;
  import Icon from './Icon.svelte';
  let {
    label,
    checked = $bindable(false),
    onchange = () => {},
    disabled = false,
    description = '',
    icon = '',
  }: {
    label: string;
    checked?: boolean;
    onchange?: (value: boolean) => void;
    disabled?: boolean;
    description?: string;
    icon?: string;
  } = $props();

  const SWITCH_CLASSES =
    'flex min-h-11 cursor-pointer flex-row items-center justify-between gap-4 px-0 py-1 text-[length:0.85rem] text-[var(--text)]';
  const CAPTION_CLASSES = 'flex min-w-0 items-center gap-2.5';
  const DESCRIPTION_CLASSES =
    'mt-1 block text-[length:0.75rem] leading-[1.4] text-[var(--text-muted)]';
  const INPUT_CLASSES =
    "relative m-0 h-11 min-h-11 w-11 min-w-11 cursor-inherit appearance-none rounded-lg border-0 bg-transparent p-0 flex-[0_0_44px] before:absolute before:left-[3px] before:top-[11px] before:box-border before:h-[22px] before:w-[38px] before:rounded-[20px] before:border before:border-solid before:content-[''] after:absolute after:left-[7px] after:top-[15px] after:h-[14px] after:w-[14px] after:rounded-full after:transition-transform after:duration-150 after:content-[''] focus-visible:[outline:2px_solid_var(--accent)] focus-visible:[outline-offset:2px] motion-reduce:after:transition-none";
  const UNCHECKED_CLASSES =
    'before:border-[var(--border)] before:bg-[var(--canvas)] after:bg-[var(--text-muted)]';
  const CHECKED_CLASSES =
    'before:border-[var(--accent)] before:bg-[var(--accent-surface)] after:translate-x-4 after:bg-[var(--text)]';
</script>

<label
  class={`switch-field check ${SWITCH_CLASSES} ${disabled ? 'cursor-default opacity-55' : ''}`}
  class:disabled
>
  <span class={`caption ${CAPTION_CLASSES}`}
    >{#if icon}<Icon name={icon} size={18} />{/if}<span
      >{label}{#if description}<small class={DESCRIPTION_CLASSES} id={uid}>{description}</small
        >{/if}</span
    ></span
  >
  <input
    class={`${INPUT_CLASSES} ${checked ? CHECKED_CLASSES : UNCHECKED_CLASSES}`}
    type="checkbox"
    role="switch"
    aria-label={label}
    aria-describedby={description ? uid : undefined}
    {checked}
    {disabled}
    onchange={(event) => {
      checked = event.currentTarget.checked;
      onchange(checked);
    }}
  />
</label>
