<script lang="ts">
  import { id } from '../lib/id';
  let {
    label,
    value,
    options,
    onchange,
  }: {
    label: string;
    value: string;
    options: { value: string; label: string }[];
    onchange: (value: string) => void;
  } = $props();
  const name = `segment-${id()}`;
</script>

<div class="segments" role="radiogroup" aria-label={label}>
  {#each options as option}
    <label class:selected={value === option.value}>
      <input
        class="choice-input"
        type="radio"
        {name}
        value={option.value}
        checked={value === option.value}
        onchange={() => onchange(option.value)}
      />
      <span>{option.label}</span>
    </label>
  {/each}
</div>
