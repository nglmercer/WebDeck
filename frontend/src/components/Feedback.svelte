<script lang="ts">
  import type { Snippet } from 'svelte';
  import { useTranslations, common } from '../lib/i18n';
  const t = useTranslations();

  let {
    error = $bindable(),
    notice = $bindable(),
    children,
  }: { error: string; notice: string; children?: Snippet } = $props();
</script>

<div class="notifications">
  {@render children?.()}
  {#if error}<div class="banner error" role="alert">
      <span>{t.message(error)}</span><button
        aria-label={t(common.dismissError)}
        onclick={() => (error = '')}>×</button
      >
    </div>{/if}
  {#if notice}<div class="banner" role="status">
      <span>{t.message(notice)}</span><button
        aria-label={t(common.dismissNotice)}
        onclick={() => (notice = '')}>×</button
      >
    </div>{/if}
</div>
