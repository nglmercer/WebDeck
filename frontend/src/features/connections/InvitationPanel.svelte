<script lang="ts">
  import Icon from '../../components/Icon.svelte';
  import { useTranslations } from '../../lib/i18n';
  import type { InvitationPresentation } from './invitation';
  const t = useTranslations();
  let { invitation }: { invitation: InvitationPresentation } = $props();
  let expanded = $state(false);
  const terminal = $derived(
    ['approved', 'rejected', 'expired'].includes(invitation.progress) || invitation.expired,
  );

  const INVITATION_CLASSES = 'm-0 min-w-0 max-w-none border-0 bg-transparent p-0';
  const HEADING_CLASSES = 'flex items-center justify-between gap-3';
  const TITLE_CLASSES = 'm-0 text-[length:1rem]';
  const BUTTON_CLASSES = 'inline-flex min-h-11 items-center justify-center gap-2';
  const ICON_BUTTON_CLASSES = `${BUTTON_CLASSES} w-11 bg-transparent p-2`;
  const MOBILE_SUMMARY_CLASSES = `${BUTTON_CLASSES} hidden w-full justify-between max-[680px]:flex`;
  const QR_CLASSES = 'flex flex-col items-center gap-4 px-0 py-5 max-[680px]:py-3';
  const QR_HIDDEN_CLASSES = 'max-[680px]:hidden';
  const IMAGE_CLASSES = 'block h-auto w-[min(240px,100%)] rounded-lg bg-white p-3';
  const HOST_CLASSES = '[overflow-wrap:anywhere] text-[length:0.85rem] text-[var(--text-muted)]';
  const HINT_CLASSES = 'm-0 max-w-[32ch] text-center';
  const RESULT_CLASSES = 'grid justify-items-center gap-4 px-3 py-8 text-center';
</script>

<section
  class={`invitation ${INVITATION_CLASSES}`}
  class:detected={invitation.progress === 'pending'}
  data-guide="connection-invitation"
>
  <div
    class={`invitation-heading ${HEADING_CLASSES} ${invitation.progress === 'pending' ? QR_HIDDEN_CLASSES : ''}`}
  >
    <h3 class={TITLE_CLASSES}>{t('pairing.flow.invitation')}</h3>
    <button
      type="button"
      class={`icon-button ${ICON_BUTTON_CLASSES}`}
      disabled={invitation.working || invitation.tutorial}
      aria-label={t('connections.refreshConnection')}
      onclick={invitation.refresh}><Icon name="refresh" size={20} /></button
    >
  </div>
  {#if invitation.progress === 'pending'}
    <button
      class={`mobile-summary ${MOBILE_SUMMARY_CLASSES}`}
      aria-expanded={expanded}
      onclick={() => (expanded = !expanded)}
      ><Icon name="grid" size={20} />{t('connections.showQr')}<Icon
        name={expanded ? 'chevron-up' : 'chevron-down'}
        size={18}
      /></button
    >
  {/if}
  <div
    class={`qr-content ${QR_CLASSES} ${invitation.progress === 'pending' && !expanded ? QR_HIDDEN_CLASSES : ''}`}
    class:expanded
  >
    {#if invitation.tutorial}<div class={`placeholder ${RESULT_CLASSES}`}>
        <Icon name="grid" size={64} />
        <p>{t('guides.library.invitationPlaceholder')}</p>
      </div>
    {:else if !terminal && invitation.qr}<img
        class={IMAGE_CLASSES}
        src={invitation.qr}
        alt={t('connections.phoneQrAlt')}
        width="240"
        height="240"
      />{/if}
    {#if terminal}
      <div class={`result ${RESULT_CLASSES}`} role="status">
        <Icon name={invitation.progress === 'approved' ? 'check' : 'devices'} size={38} />
        <p>
          {t(
            invitation.progress === 'approved'
              ? 'devices.deviceConnectedSuccess'
              : invitation.progress === 'rejected'
                ? 'pairing.pairRejected'
                : 'pairing.pairExpired',
          )}
        </p>
      </div>
    {:else}
      <a
        class={`host ${HOST_CLASSES}`}
        aria-label={t('connections.connectionLink')}
        href={invitation.url}
        target="_blank"
        rel="noreferrer">{new URL(invitation.url).host}</a
      >
      <button
        class={`copy ${BUTTON_CLASSES}`}
        type="button"
        onclick={invitation.copy}
        disabled={invitation.tutorial}
        ><Icon name="copy" size={18} />{t('connections.copyLink')}</button
      >
      <p class={`hint ${HINT_CLASSES}`}>
        {t(
          invitation.progress === 'pending'
            ? 'pairing.flow.received'
            : 'connections.scanApproveShort',
        )}
      </p>
    {/if}
  </div>
</section>
