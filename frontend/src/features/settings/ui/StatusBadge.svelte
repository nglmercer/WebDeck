<script lang="ts">
  let { label, tone = 'neutral' }: { label: string; tone?: 'neutral' | 'success' | 'error' } =
    $props();

  const BADGE_CLASSES =
    'inline-flex items-center gap-1.5 px-[9px] py-[5px] border border-solid border-[var(--border-subtle)] rounded-md text-[length:0.75rem] text-[var(--text-muted)] data-[tone=success]:text-[#adc3b4] data-[tone=error]:text-[#d2aaaa]';
  const DOT_CLASSES = 'h-[5px] w-[5px] rounded-full bg-current';
</script>

<span class={`status-badge ${BADGE_CLASSES}`} data-tone={tone}
  ><span class={DOT_CLASSES} aria-hidden="true"></span>{label}</span
>
