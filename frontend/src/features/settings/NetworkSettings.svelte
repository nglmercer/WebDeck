<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Icon from '../../components/Icon.svelte';
  import StatusBadge from './ui/StatusBadge.svelte';
  import NumberField from '../../components/NumberField.svelte';
  import SwitchField from '../../components/SwitchField.svelte';
  import { onMount, onDestroy } from 'svelte';
  import { useTranslations, common } from '../../lib/i18n';
  import { request } from '../../lib/api/client';
  import { credentials } from '../../lib/api/http';
  import type { NetworkSettings, NetworkStatus } from '../../lib/contracts';
  const t = useTranslations();
  let { attempt }: { attempt: (work: () => Promise<void>) => Promise<void> } = $props();
  let settings = $state<NetworkSettings>({ enabled: false, address: '', port: 5000 });
  let status = $state<NetworkStatus | null>(null);
  let validPort = $state(true);
  let qrOpen = $state(false);
  let loading = $state(true),
    working = $state(false),
    error = $state(''),
    qr = $state('');
  let destroyed = false;
  let generation = 0;
  onDestroy(() => {
    destroyed = true;
    generation++;
    if (qr) URL.revokeObjectURL(qr);
  });
  function closeQr() {
    qrOpen = false;
    generation++;
    if (qr) URL.revokeObjectURL(qr);
    qr = '';
  }
  async function loadQr() {
    const current = ++generation;
    if (qr) URL.revokeObjectURL(qr);
    qr = '';
    if (!status?.settings.enabled) return;
    const response = await fetch('/api/v2/network/qr', {
      headers: credentials(),
      cache: 'no-store',
    });
    if (!response.ok) throw new Error(t('connections.phoneQrFailed'));
    const blob = await response.blob();
    if (destroyed || current !== generation) return;
    qr = URL.createObjectURL(blob);
  }
  async function display(value: NetworkStatus) {
    generation++;
    status = value;
    settings = { ...value.settings };
    if (qr) URL.revokeObjectURL(qr);
    qr = '';
    if (!value.settings.enabled) {
      qrOpen = false;
      return;
    }
    if (qrOpen) await loadQr();
  }
  async function load() {
    loading = true;
    error = '';
    try {
      const value = await request<NetworkStatus>('network', 'NetworkStatus');
      if (!destroyed) await display(value);
    } catch (e) {
      if (!destroyed) error = e instanceof Error ? e.message : String(e);
    } finally {
      if (!destroyed) loading = false;
    }
  }
  async function apply() {
    if (!validPort) return;
    working = true;
    try {
      const value = await request<NetworkStatus>('network', 'NetworkStatus', {
        method: 'PUT',
        body: JSON.stringify(settings),
      });
      if (!destroyed) await display(value);
    } finally {
      if (!destroyed) working = false;
    }
  }
  onMount(() => {
    void load();
  });

  const HEADING_TITLE_CLASSES = 'm-0 text-[length:0.95rem] font-semibold';
  const REFRESH_BUTTON_CLASSES = 'flex items-center justify-center border-0 bg-transparent p-2.5';
  const QR_IMAGE_CLASSES = '[margin-left:auto] [margin-right:auto] my-4 block h-auto max-w-full';
  const QR_LINK_CLASSES = '[overflow-wrap:anywhere] text-[length:0.8rem]';
</script>

<section
  class="network-card m-0 min-w-0 max-w-none border border-solid border-[var(--border-subtle)] p-5 max-[600px]:p-4"
>
  <header class="network-heading flex items-center justify-between gap-3">
    <h3 class={HEADING_TITLE_CLASSES}>{t('connections.phoneAccess')}</h3>
    <button
      class={REFRESH_BUTTON_CLASSES}
      aria-label={t('connections.refreshConnection')}
      disabled={loading || working}
      onclick={load}><Icon name="refresh" size={18} /></button
    >
  </header>
  {#if loading}<p role="status">{t('integrations.loadingConnectionStatus')}</p>
  {:else if error}<p role="alert">{t.message(error)}</p>
    <button onclick={load}>{t(common.retry)}</button>
  {:else}
    <fieldset class="m-0 border-0 p-0" disabled={working}>
      <SwitchField
        label={t('connections.enablePhoneAccess')}
        checked={settings.enabled}
        onchange={(value) => (settings.enabled = value)}
      />
      <div
        class="network-fields mb-3.5 grid grid-cols-[minmax(0,1.5fr)_minmax(136px,1fr)] items-end gap-3 max-[600px]:grid-cols-1 max-[600px]:gap-0"
      >
        <label
          >{t('connections.computerAddress')}<input
            bind:value={settings.address}
            placeholder={status?.suggested_address}
          /></label
        >
        <NumberField
          controls
          onvalidity={(valid) => (validPort = valid)}
          label={t('connections.phonePort')}
          value={settings.port}
          min={1}
          max={65535}
          onchange={(value) => (settings.port = value)}
        />
      </div>
      <div class="network-actions flex flex-wrap items-center gap-2 max-[600px]:mt-4">
        <button
          class="primary border-[#555963] bg-[#363940] text-[var(--text)] hover:bg-[#444850]"
          disabled={!validPort}
          onclick={() => attempt(apply)}
          >{working ? t(common.applying) : t('connections.applyPhoneAccess')}</button
        >
        <button
          disabled={!status?.suggested_address}
          onclick={() => {
            if (status) settings.address = status.suggested_address;
          }}>{t('connections.useDetectedAddress')}</button
        >
      </div>
    </fieldset>
    <p class="apply-help mb-4 mt-3 text-[length:0.75rem]">{t('connections.networkApplyNote')}</p>
    <div
      class="network-footer flex flex-wrap items-center justify-between gap-2 border-0 border-t-1 border-solid border-[var(--border-subtle)] pt-3.5"
    >
      <span role="status"
        ><StatusBadge
          label={t(
            status?.settings.enabled ? 'connections.networkReady' : 'connections.networkOff',
          )}
          tone={status?.settings.enabled ? 'success' : 'neutral'}
        /></span
      >
      {#if status?.settings.enabled}<button
          class="flex items-center gap-2"
          onclick={() =>
            attempt(async () => {
              qrOpen = true;
              await loadQr();
            })}><Icon name="grid" size={16} />{t('connections.showQr')}</button
        >{/if}
    </div>
  {/if}
  {#if qrOpen && status?.settings.enabled}<Modal
      nonModal
      label={t('connections.showQr')}
      width="440px"
      close={closeQr}
    >
      <div class="heading m-0">
        <h2 class="m-0">{t('connections.showQr')}</h2>
        <button onclick={closeQr}>{t(common.close)}</button>
      </div>
      <div class="network-qr text-center">
        {#if qr}<img
            class={QR_IMAGE_CLASSES}
            src={qr}
            alt={t('connections.phoneQrAlt')}
            width="240"
            height="240"
          />{:else}<p role="status">
            {t('integrations.loadingConnectionStatus')}
          </p>{/if}
        <a class={QR_LINK_CLASSES} href={status.url} target="_blank" rel="noreferrer"
          >{status.url}</a
        >
      </div>
      <ol>
        <li>{t('connections.phonePairStep')}</li>
        <li>{t('connections.phoneScanStep')}</li>
        <li>{t('connections.phoneTokenStep')}</li>
      </ol>
      <button onclick={load}>{t('connections.refreshConnection')}</button>
    </Modal>{/if}
</section>
