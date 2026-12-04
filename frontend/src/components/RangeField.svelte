<script lang="ts">
  import { id } from '../lib/id';
  let {
    label,
    value,
    min = 0,
    max = 100,
    step = 1,
    unit = '',
    onchange,
  }: {
    label: string;
    value: number;
    min?: number;
    max?: number;
    step?: number;
    unit?: string;
    onchange: (value: number) => void;
  } = $props();
  const inputId = `range-${id()}`;
</script>

<div class="range-field">
  <div class="range-heading">
    <label for={inputId}>{label}</label>
    <div class="number">
      <input
        type="number"
        aria-label={label}
        aria-describedby={unit ? `${inputId}-unit` : undefined}
        {min}
        {max}
        {step}
        {value}
        required
        oninput={(event) => {
          if (event.currentTarget.checkValidity()) onchange(event.currentTarget.valueAsNumber);
        }}
      />{#if unit}<span id={`${inputId}-unit`}>{unit}</span>{/if}
    </div>
  </div>
  <input
    id={inputId}
    type="range"
    {min}
    {max}
    {step}
    {value}
    style={`--fill:${(100 * (value - min)) / (max - min)}%`}
    oninput={(event) => onchange(event.currentTarget.valueAsNumber)}
  />
  <div class="bounds" aria-hidden="true"><span>{min}</span><span>{max}</span></div>
</div>
