import { useEffect, useState } from 'preact/hooks';
import { api } from '../lib/api';
import type { LogCategory, LogEntry } from '../types';

interface Props {
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

export function LogsPage({ notify }: Props) {
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [category, setCategory] = useState<LogCategory | 'all'>('all');
  const [query, setQuery] = useState('');

  const load = () => {
    api
      .getLogs(category === 'all' ? null : category, query)
      .then(setLogs)
      .catch(() => {});
  };

  useEffect(() => {
    load();
    const id = window.setInterval(load, 2000);
    return () => window.clearInterval(id);
  }, [category, query]);

  const handleClear = async () => {
    await api.clearLogs();
    setLogs([]);
    notify('Logs cleared.', 'info');
  };

  const handleExportCopy = async () => {
    const text = await api.exportLogs();
    await navigator.clipboard.writeText(text);
    notify('Exported redacted logs to clipboard.', 'success');
  };

  const handleCopyDiag = async () => {
    const diag = await api.getDiagnosticReport();
    await navigator.clipboard.writeText(diag);
    notify('Copied diagnostic summary to clipboard (sensitive data redacted).', 'success');
  };

  return (
    <div class="col" style="gap:10px;flex:1;min-height:0">
      <div class="card row-between" style="flex-wrap:wrap">
        <div class="row" style="flex-wrap:wrap">
          {(['all', 'connection', 'error', 'core', 'dns', 'network'] as const).map((cat) => (
            <button
              key={cat}
              class={`btn btn-sm ${category === cat ? 'btn-gold' : ''}`}
              onClick={() => setCategory(cat)}
            >
              {cat.toUpperCase()}
            </button>
          ))}
        </div>
        <div class="row">
          <span class="badge badge-green">🔒 Sensitive Data Auto-Redacted</span>
          <button class="btn btn-sm" onClick={handleCopyDiag}>🩺 Copy Diagnostics</button>
          <button class="btn btn-sm" onClick={handleExportCopy}>📋 Export Logs</button>
          <button class="btn btn-sm btn-danger" onClick={handleClear}>🗑 Clear</button>
        </div>
      </div>

      <input
        class="input"
        placeholder="Filter logs by keyword, domain, core message..."
        value={query}
        onInput={(e) => setQuery((e.target as HTMLInputElement).value)}
      />

      <div
        class="card mono"
        style="flex:1;overflow-y:auto;font-size:11.5px;background:var(--bg-input);padding:10px 12px"
      >
        {logs.length === 0 ? (
          <div style="color:var(--text-muted);text-align:center;padding:24px">No log entries match this filter.</div>
        ) : (
          [...logs].reverse().map((entry) => {
            const color =
              entry.level === 'error'
                ? 'var(--crimson)'
                : entry.level === 'warn'
                ? 'var(--amber)'
                : 'var(--text-secondary)';
            const time = new Date(entry.timestamp * 1000).toLocaleTimeString();
            return (
              <div key={entry.id} style="padding:3px 0;border-bottom:1px solid var(--border-subtle);word-break:break-word">
                <span style="color:var(--text-muted)">[{time}]</span>{' '}
                <span style={`color:${color};font-weight:700`}>[{entry.category.toUpperCase()}]</span>{' '}
                <span>{entry.message}</span>
              </div>
            );
          })
        )}
      </div>
    </div>
  );
}
