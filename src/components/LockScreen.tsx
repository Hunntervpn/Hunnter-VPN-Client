import { useState } from 'preact/hooks';
import { Logo } from './Logo';
import { IconLock } from './Icons';

interface Props {
  onUnlock: (password: string) => Promise<void>;
}

export function LockScreen({ onUnlock }: Props) {
  const [password, setPassword] = useState('');
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const submit = async (e: Event) => {
    e.preventDefault();
    setBusy(true);
    setErr(null);
    try {
      await onUnlock(password);
    } catch (ex) {
      setErr(String(ex));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      style="position:fixed;inset:0;z-index:300;background:radial-gradient(circle at 50% 35%, rgba(0,240,224,0.16), var(--bg-root) 70%);display:flex;align-items:center;justify-content:center"
    >
      <form class="card" style="width:360px;text-align:center;padding:28px 24px" onSubmit={submit}>
        <div style="display:flex;justify-content:center;margin-bottom:12px">
          <Logo size={64} withTile glow />
        </div>
        <h2 style="color:var(--accent-soft);margin-bottom:4px">Hunnter_VPN Vault Locked</h2>
        <p style="font-size:12px;color:var(--text-secondary);margin-bottom:16px">
          Enter your application password to decrypt servers and settings.
        </p>
        {err && <div class="alert-banner error" style="margin-bottom:10px;text-align:start">{err}</div>}
        <input
          class="input"
          type="password"
          autoFocus
          placeholder="Application password"
          value={password}
          onInput={(e) => setPassword((e.target as HTMLInputElement).value)}
        />
        <button class="btn btn-primary" style="width:100%;margin-top:12px" type="submit" disabled={busy}>
          <IconLock size={14} color="currentColor" />
          <span>{busy ? 'Unlocking...' : 'Unlock Hunnter_VPN'}</span>
        </button>
      </form>
    </div>
  );
}
