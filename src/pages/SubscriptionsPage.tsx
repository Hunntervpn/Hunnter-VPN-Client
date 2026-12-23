import { useState } from 'preact/hooks';
import { api } from '../lib/api';
import { formatBytes, formatTimestamp } from '../lib/format';
import type { Subscription } from '../types';

interface Props {
  subscriptions: Subscription[];
  onRefreshData: () => Promise<void>;
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

export function SubscriptionsPage({ subscriptions, onRefreshData, notify }: Props) {
  const [name, setName] = useState('');
  const [url, setUrl] = useState('');
  const [intervalHours, setIntervalHours] = useState(12);
  const [autoRefresh, setAutoRefresh] = useState(true);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [busyAll, setBusyAll] = useState(false);

  const handleSave = async (e: Event) => {
    e.preventDefault();
    if (!url.trim()) return;
    const existing = editingId ? subscriptions.find((s) => s.id === editingId) : null;
    const sub: Subscription = existing
      ? { ...existing, name: name.trim() || existing.name, url: url.trim(), auto_refresh: autoRefresh, refresh_interval_hours: intervalHours }
      : {
          id: '',
          name: name.trim() || 'My Subscription',
          url: url.trim(),
          enabled: true,
          auto_refresh: autoRefresh,
          refresh_interval_hours: intervalHours,
          last_updated: null,
          last_error: null,
          server_count: 0,
          upload_bytes: null,
          download_bytes: null,
          total_bytes: null,
          expire_timestamp: null,
        };
    try {
      const saved = await api.saveSubscription(sub);
      await onRefreshData();
      setName('');
      setUrl('');
      setEditingId(null);
      notify(`Saved subscription '${saved.name}'. Refreshing servers...`, 'info');
      setBusyId(saved.id);
      try {
        const refreshed = await api.refreshSubscription(saved.id);
        await onRefreshData();
        notify(`Loaded ${refreshed.server_count} server(s) from '${refreshed.name}'.`, 'success');
      } catch (err) {
        await onRefreshData();
        notify(`Subscription saved, but refresh failed: ${err}`, 'error');
      } finally {
        setBusyId(null);
      }
    } catch (ex) {
      notify(String(ex), 'error');
    }
  };

  const handleRefreshOne = async (sub: Subscription) => {
    setBusyId(sub.id);
    try {
      const updated = await api.refreshSubscription(sub.id);
      await onRefreshData();
      notify(`Updated '${updated.name}': ${updated.server_count} server(s).`, 'success');
    } catch (e) {
      await onRefreshData();
      notify(`Refresh failed: ${e}`, 'error');
    } finally {
      setBusyId(null);
    }
  };

  const handleRefreshAll = async () => {
    setBusyAll(true);
    try {
      await api.refreshAllSubscriptions();
      await onRefreshData();
      notify('Finished updating all enabled subscriptions.', 'success');
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setBusyAll(false);
    }
  };

  const handleToggleEnabled = async (sub: Subscription) => {
    await api.saveSubscription({ ...sub, enabled: !sub.enabled });
    await onRefreshData();
  };

  const handleDelete = async (sub: Subscription) => {
    await api.deleteSubscription(sub.id, true);
    await onRefreshData();
    notify(`Deleted subscription '${sub.name}' and its servers.`, 'info');
  };

  return (
    <div class="col" style="gap:12px">
      {/* Add / Edit Form */}
      <form class="card col" onSubmit={handleSave}>
        <div class="row-between">
          <div class="card-title">🔗 {editingId ? 'Edit Subscription' : 'Add Subscription URL'}</div>
          <button
            type="button"
            class="btn btn-sm"
            onClick={handleRefreshAll}
            disabled={busyAll || subscriptions.length === 0}
          >
            {busyAll ? '⏳ Refreshing All...' : '🔄 Refresh All Subscriptions'}
          </button>
        </div>

        <div class="grid-3">
          <div>
            <label class="field-label">Subscription Name</label>
            <input
              class="input"
              placeholder="e.g. Global Nodes"
              value={name}
              onInput={(e) => setName((e.target as HTMLInputElement).value)}
            />
          </div>
          <div style="grid-column:span 2">
            <label class="field-label">Subscription URL (HTTP / HTTPS)</label>
            <input
              class="input mono"
              required
              placeholder="https://provider.example/sub/..."
              value={url}
              onInput={(e) => setUrl((e.target as HTMLInputElement).value)}
            />
          </div>
        </div>

        <div class="row-between" style="flex-wrap:wrap">
          <div class="row">
            <label class="row" style="font-size:12px;cursor:pointer">
              <input
                type="checkbox"
                checked={autoRefresh}
                onChange={(e) => setAutoRefresh((e.target as HTMLInputElement).checked)}
              />
              Auto-refresh every
            </label>
            <select
              class="select"
              style="width:auto"
              value={intervalHours}
              onChange={(e) => setIntervalHours(Number((e.target as HTMLSelectElement).value))}
            >
              <option value={1}>1 hour</option>
              <option value={6}>6 hours</option>
              <option value={12}>12 hours</option>
              <option value={24}>24 hours</option>
              <option value={72}>72 hours</option>
            </select>
          </div>
          <div class="row">
            {editingId && (
              <button
                type="button"
                class="btn"
                onClick={() => {
                  setEditingId(null);
                  setName('');
                  setUrl('');
                }}
              >
                Cancel Edit
              </button>
            )}
            <button type="submit" class="btn btn-gold">
              {editingId ? 'Update Subscription' : '+ Add & Fetch'}
            </button>
          </div>
        </div>
      </form>

      {/* Subscriptions List */}
      {subscriptions.length === 0 ? (
        <div class="card" style="text-align:center;padding:34px;color:var(--text-muted)">
          No subscriptions configured yet. Add a subscription URL above to automatically sync and group servers.
        </div>
      ) : (
        <div class="col" style="gap:10px">
          {subscriptions.map((sub) => {
            const used = (sub.upload_bytes ?? 0) + (sub.download_bytes ?? 0);
            const hasQuota = sub.total_bytes != null && sub.total_bytes > 0;
            const remaining = hasQuota ? Math.max(0, sub.total_bytes! - used) : null;
            const pct = hasQuota ? Math.min(100, (used / sub.total_bytes!) * 100) : 0;

            return (
              <div class="card col" key={sub.id} style="gap:8px">
                <div class="row-between">
                  <div class="row">
                    <div
                      class={`switch ${sub.enabled ? 'on' : ''}`}
                      onClick={() => handleToggleEnabled(sub)}
                      title="Enable / Disable Subscription"
                    >
                      <div class="switch-thumb" />
                    </div>
                    <div>
                      <div style="font-weight:700;font-size:14px">
                        {sub.name} <span class="badge">{sub.server_count} servers</span>
                      </div>
                      <div class="mono" style="font-size:11px;color:var(--text-muted)">
                        {sub.url.length > 72 ? `${sub.url.slice(0, 72)}…` : sub.url}
                      </div>
                    </div>
                  </div>
                  <div class="row">
                    <button
                      class="btn btn-sm btn-gold"
                      onClick={() => handleRefreshOne(sub)}
                      disabled={busyId === sub.id}
                    >
                      {busyId === sub.id ? 'Updating...' : '🔄 Refresh'}
                    </button>
                    <button
                      class="btn btn-sm"
                      onClick={() => {
                        setEditingId(sub.id);
                        setName(sub.name);
                        setUrl(sub.url);
                        setIntervalHours(sub.refresh_interval_hours);
                        setAutoRefresh(sub.auto_refresh);
                      }}
                    >
                      ✎ Edit
                    </button>
                    <button class="btn btn-sm btn-danger" onClick={() => handleDelete(sub)}>
                      🗑 Delete
                    </button>
                  </div>
                </div>

                {sub.last_error && (
                  <div class="alert-banner error">Last Error: {sub.last_error}</div>
                )}

                <div class="grid-3" style="font-size:11.5px;color:var(--text-secondary)">
                  <div>Last Updated: <strong>{formatTimestamp(sub.last_updated)}</strong></div>
                  <div>
                    Expiration:{' '}
                    <strong>
                      {sub.expire_timestamp
                        ? new Date(sub.expire_timestamp * 1000).toLocaleDateString()
                        : 'Not provided by server'}
                    </strong>
                  </div>
                  <div>
                    Traffic Quota:{' '}
                    <strong>
                      {hasQuota
                        ? `${formatBytes(used)} / ${formatBytes(sub.total_bytes!)} (${formatBytes(remaining!)} left)`
                        : 'Not provided by server'}
                    </strong>
                  </div>
                </div>

                {hasQuota && (
                  <div style="height:6px;border-radius:99px;background:var(--bg-input);overflow:hidden">
                    <div
                      style={`height:100%;width:${pct.toFixed(1)}%;background:linear-gradient(90deg,var(--gold-500),var(--gold-200))`}
                    />
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
