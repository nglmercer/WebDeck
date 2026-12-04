<script lang="ts">
  import { onMount, onDestroy, untrack } from 'svelte';
  import { tutorialActive } from '../learn/tour-state';
  import { useTranslations, common } from '../../lib/i18n';
  import { request } from '../../lib/api/client';
  import { onConnectionChange } from '../../lib/api/realtime';
  import { credentials } from '../../lib/api/http';
  import type {
    ConnectionStatus,
    ConnectionInvitation,
    ConnectionProgress,
  } from '../../lib/contracts';
  import Modal from '../../components/Modal.svelte';
  import { connectionInvitation } from './invitation';
  import Icon from '../../components/Icon.svelte';
  import StatusBadge from '../settings/ui/StatusBadge.svelte';
  import SettingsCard from '../settings/ui/SettingsCard.svelte';
  import ChoiceField from '../settings/ui/ChoiceField.svelte';
  import NetworkSettings from '../settings/NetworkSettings.svelte';
  import DeviceSettings from '../settings/DeviceSettings.svelte';
  const t = useTranslations();
  let connected = $state(false);
  let diagnosticsOpen = $state(false);
  async function closeInvitation() {
    if ($tutorialActive) return;
    if (working) return;
    if (invitation)
      await request(
        `connection/invitations/${encodeURIComponent(invitation.id)}`,
        'ConnectionProgress',
        { method: 'DELETE' },
      );
    invitation = null;
    clearTimeout(timer);
    if (qr) URL.revokeObjectURL(qr);
    qr = '';
  }
  onMount(() => onConnectionChange((value) => (connected = value)));
  let {
    attempt,
    guidePart,
    transport = $bindable('http'),
    trigger = 0,
  }: {
    guidePart?: string | undefined;
    trigger?: number;
    transport?: 'http' | 'socket';
    attempt: (work: () => Promise<void>) => Promise<void>;
  } = $props();
  let status = $state<ConnectionStatus | null>(null),
    invitation = $state<ConnectionInvitation | null>(null);
  let progress = $state('waiting'),
    working = $state(false),
    qr = $state(''),
    expired = $state(false),
    error = $state('');
  let destroyed = false,
    generation = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let refresh: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => {
    connectionInvitation.set(null);
    destroyed = true;
    generation++;
    clearTimeout(timer);
    clearTimeout(refresh);
    if (qr) URL.revokeObjectURL(qr);
  });
  async function load() {
    try {
      const value = await request<ConnectionStatus>('connection/status', 'ConnectionStatus');
      if (destroyed) return;
      if (!$tutorialActive && status && invitation && status.network.url !== value.network.url) {
        expired = true;
        if (qr) URL.revokeObjectURL(qr);
        qr = '';
        if (progress !== 'approved' && !working && value.listener_started) {
          await request(
            `connection/invitations/${encodeURIComponent(invitation.id)}`,
            'ConnectionProgress',
            { method: 'DELETE' },
          );
          await start();
        }
      }
      status = value;
      if (invitation && !expired) {
        const current = await request<ConnectionProgress>(
          `connection/invitations/${encodeURIComponent(invitation.id)}`,
          'ConnectionProgress',
        );
        if (!destroyed) {
          progress = current.state;
          if (['approved', 'rejected', 'expired'].includes(progress) && qr) {
            URL.revokeObjectURL(qr);
            qr = '';
          }
        }
      }
      error = '';
    } catch (e) {
      if (!destroyed) error = e instanceof Error ? e.message : String(e);
    }
    if (!destroyed) refresh = setTimeout(() => void load(), 5000);
  }
  async function start() {
    if ($tutorialActive) return;
    if (working) return;
    working = true;
    const current = ++generation;
    clearTimeout(timer);
    try {
      const value = await request<ConnectionStatus>('connection/start', 'ConnectionStatus', {
        method: 'POST',
      });
      if (destroyed || current !== generation) return;
      status = value;
      const invite = await request<ConnectionInvitation>(
        'connection/invitations',
        'ConnectionInvitation',
        { method: 'POST' },
      );
      const response = await fetch(
        `/api/v2/connection/invitations/${encodeURIComponent(invite.id)}/qr`,
        { headers: credentials(), cache: 'no-store' },
      );
      if (!response.ok) throw new Error(t('connections.phoneQrFailed'));
      const blob = await response.blob();
      if (destroyed || current !== generation) return;
      if (qr) URL.revokeObjectURL(qr);
      qr = URL.createObjectURL(blob);
      invitation = invite;
      progress = 'waiting';
      expired = false;
      timer = setTimeout(
        () => {
          expired = true;
          if (qr) URL.revokeObjectURL(qr);
          qr = '';
        },
        Math.max(0, invite.expires_at * 1000 - Date.now()),
      );
    } finally {
      if (!destroyed) working = false;
    }
  }
  const guideInvite = $derived(guidePart === 'invite');
  const shownInvitation = $derived(
    guideInvite ? { id: 'example', url: 'https://example.com', expires_at: 0 } : invitation,
  );
  const shownProgress = $derived(guideInvite ? 'waiting' : progress);
  $effect(() => {
    if (guidePart !== 'diagnostics') return;
    const previous = untrack(() => diagnosticsOpen);
    diagnosticsOpen = true;
    return () => {
      diagnosticsOpen = previous;
    };
  });
  $effect(() => {
    connectionInvitation.set(
      shownInvitation
        ? {
            url: shownInvitation.url,
            qr,
            progress: shownProgress,
            expired,
            working,
            tutorial: guideInvite,
            close: () => void attempt(closeInvitation),
            refresh: () => void attempt(start),
            copy: () => void attempt(() => navigator.clipboard.writeText(shownInvitation!.url)),
          }
        : null,
    );
  });
  let lastTrigger = 0;
  $effect(() => {
    if (trigger > lastTrigger) {
      lastTrigger = trigger;
      void attempt(start);
    }
  });
  onMount(() => void load());

  const PAGE_CLASSES = 'flex min-w-0 flex-col gap-5';
  const PAGE_TITLE_CLASSES =
    'm-0 text-[length:1.35rem] font-semibold tracking-[-0.02em] max-[800px]:text-[length:1.2rem]';
  const PAGE_INTRO_CLASSES = 'mb-0 ml-0 mr-0 mt-2';
  const STACK_CLASSES = 'flex min-w-0 flex-col gap-5';
  const CONNECTION_HEADING_CLASSES = 'flex flex-wrap items-center justify-between gap-3';
  const CONNECT_STRIP_CLASSES =
    'flex items-center gap-4 rounded-[10px] border border-solid border-[var(--border-subtle)] bg-[var(--surface)] px-5 py-4.5 max-[600px]:flex-wrap max-[600px]:gap-3 max-[600px]:p-4';
  const CONNECT_ICON_CLASSES = 'flex items-center text-[var(--text-muted)] max-[600px]:hidden';
  const CONNECT_COPY_CLASSES = 'min-w-0 flex-1';
  const CONNECT_TITLE_CLASSES = 'text-[length:0.9rem] font-semibold';
  const CONNECT_TEXT_CLASSES = 'mb-0 mt-1';
  const BUTTON_CLASSES = 'inline-flex min-h-11 items-center justify-center gap-2';
  const CONNECT_BUTTON_CLASSES = `${BUTTON_CLASSES} max-[600px]:w-full`;
  const COLUMNS_CLASSES =
    'grid grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)] items-start gap-5 max-[1100px]:grid-cols-1';
  const UTILITIES_CLASSES =
    'flex flex-wrap gap-x-5 gap-y-2 border-0 border-t-1 border-solid border-[var(--border-subtle)] pt-3';
  const UTILITY_BUTTON_CLASSES = `${BUTTON_CLASSES} border-0 bg-transparent px-0 py-2 text-left text-[var(--text-muted)]`;
  const MODAL_HEADING_CLASSES = 'm-0';
  const MODAL_TITLE_CLASSES = 'm-0';
  const WRAP_CLASSES = '[overflow-wrap:anywhere]';
</script>

<div class={`settings-page connection-page ${PAGE_CLASSES}`}>
  <div class={`connection-heading ${CONNECTION_HEADING_CLASSES}`}>
    <div class="settings-page-heading">
      <h2 class={PAGE_TITLE_CLASSES}>{t('connections.devicesConnections')}</h2>
      <p class={PAGE_INTRO_CLASSES}>{t('connections.connectionIntro')}</p>
    </div>
    <StatusBadge
      label={t(status?.listener_started ? 'connections.networkReady' : 'connections.networkOff')}
      tone={status?.listener_started ? 'success' : 'neutral'}
    />
  </div>
  {#if error}<p role="alert">{t.message(error)}</p>{/if}
  <div class={`connect-strip ${CONNECT_STRIP_CLASSES}`}>
    <span class={`connect-icon ${CONNECT_ICON_CLASSES}`}><Icon name="devices" size={25} /></span>
    <div class={CONNECT_COPY_CLASSES}>
      <strong class={CONNECT_TITLE_CLASSES}>{t('connections.connectDevice')}</strong>
      <p class={CONNECT_TEXT_CLASSES}>{t('connections.scanApproveShort')}</p>
    </div>
    <button
      class={`primary border-[#555963] bg-[#363940] text-[var(--text)] hover:bg-[#444850] ${CONNECT_BUTTON_CLASSES}`}
      disabled={working}
      onclick={() => attempt(start)}
      ><Icon name="plus" size={17} />{working
        ? t('pairing.connecting')
        : t('connections.connectDevice')}</button
    >
  </div>
  <div class={`connection-columns ${COLUMNS_CLASSES}`}>
    <DeviceSettings
      {attempt}
      tutorial={guidePart === 'device'}
      guideToken={guidePart === 'token'}
    />
    <div class={`settings-stack ${STACK_CLASSES}`}>
      <NetworkSettings {attempt} />
      <SettingsCard title={t('connections.connection')} icon="layers">
        {#snippet actions()}<span aria-label={t('connections.realtimeConnection')}
            ><StatusBadge label={t(connected ? 'common.connected' : 'common.offline')} /></span
          >{/snippet}
        <div id="settings-connection">
          <ChoiceField
            hideLabel
            label={t('connections.connection')}
            value={transport}
            options={[
              { value: 'http' as const, label: t('connections.http') },
              { value: 'socket' as const, label: t('connections.realtime') },
            ]}
            onchange={(value) => (transport = value)}
          />
        </div>
      </SettingsCard>
    </div>
  </div>
  <div class={`connection-utilities ${UTILITIES_CLASSES}`}>
    <button class={UTILITY_BUTTON_CLASSES} onclick={() => (diagnosticsOpen = true)}
      ><Icon name="bug" size={17} />{t('connections.connectionDiagnostics')}</button
    >
    {#if typeof Notification !== 'undefined'}<button
        class={UTILITY_BUTTON_CLASSES}
        onclick={() =>
          attempt(async () => {
            await Notification.requestPermission();
          })}><Icon name="devices" size={17} />{t('devices.pairingNotifications')}</button
      >{/if}
  </div>
  {#if diagnosticsOpen}<Modal
      label={t('connections.connectionDiagnostics')}
      width="640px"
      close={() => (diagnosticsOpen = false)}
    >
      <div class={`heading ${MODAL_HEADING_CLASSES}`}>
        <h2 class={MODAL_TITLE_CLASSES}>{t('connections.connectionDiagnostics')}</h2>
        <button onclick={() => (diagnosticsOpen = false)}>{t(common.close)}</button>
      </div>
      <p data-guide="connection-diagnostics">{t('connections.connectDisclosure')}</p>
      <p>{t('connections.phoneTroubleshooting')}</p>
      <p>{t('connections.originRecovery')}</p>
      {#if status}<dl>
          <dt>{t('connections.computerAddress')}</dt>
          <dd class={WRAP_CLASSES}>{status.network.settings.address}</dd>
          <dt>{t('connections.phonePort')}</dt>
          <dd>{status.network.settings.port}</dd>
        </dl>
        <ul>
          {#each status.addresses as address}<li class={WRAP_CLASSES}>
              {address.interface}: {address.address}
            </li>{/each}
        </ul>
      {/if}
    </Modal>{/if}
</div>
