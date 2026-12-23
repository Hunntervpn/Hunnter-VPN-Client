import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../lib/api';
import { decodeQrFromImageBlob, decodeQrFromVideoFrame } from '../lib/qr';

interface Props {
  initialTab?: 'clipboard' | 'file' | 'qr';
  onImported: (count: number, warnings: string[]) => void;
  onClose: () => void;
}

export function ImportModal({ initialTab = 'clipboard', onImported, onClose }: Props) {
  const [tab, setTab] = useState<'clipboard' | 'file' | 'qr'>(initialTab);
  const [text, setText] = useState('');
  const [group, setGroup] = useState('Imported');
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const [camActive, setCamActive] = useState(false);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const streamRef = useRef<MediaStream | null>(null);

  const stopCamera = () => {
    if (streamRef.current) {
      streamRef.current.getTracks().forEach((t) => t.stop());
      streamRef.current = null;
    }
    setCamActive(false);
  };

  useEffect(() => () => stopCamera(), []);

  const handlePasteClipboard = async () => {
    setErr(null);
    try {
      const clip = await navigator.clipboard.readText();
      if (!clip.trim()) {
        setErr('Clipboard is empty.');
        return;
      }
      setText(clip);
    } catch {
      setErr('Clipboard access blocked. Paste directly using Ctrl+V into the text box.');
    }
  };

  const handleImportText = async () => {
    if (!text.trim()) {
      setErr('Paste one or more server links, JSON, Clash YAML, or WireGuard .conf first.');
      return;
    }
    setBusy(true);
    setErr(null);
    try {
      const res = await api.importServersText(text, group);
      if (res.servers.length === 0) {
        setErr(res.warnings[0] || 'No valid servers detected.');
      } else {
        onImported(res.servers.length, res.warnings);
        onClose();
      }
    } catch (e) {
      setErr(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleConfigFile = async (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    setBusy(true);
    setErr(null);
    try {
      const content = await file.text();
      const res = await api.importServersText(content, group || file.name);
      if (res.servers.length === 0) {
        setErr(res.warnings[0] || 'No valid servers found in file.');
      } else {
        onImported(res.servers.length, res.warnings);
        onClose();
      }
    } catch (ex) {
      setErr(String(ex));
    } finally {
      setBusy(false);
    }
  };

  const handleQrImage = async (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    setBusy(true);
    setErr(null);
    try {
      const qrText = await decodeQrFromImageBlob(file);
      const res = await api.importServersText(qrText, group);
      if (res.servers.length === 0) {
        setErr(res.warnings[0] || 'Decoded QR does not contain a valid VPN link.');
      } else {
        onImported(res.servers.length, res.warnings);
        onClose();
      }
    } catch (ex) {
      setErr(String(ex));
    } finally {
      setBusy(false);
    }
  };

  const startWebcamQr = async () => {
    setErr(null);
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' } });
      streamRef.current = stream;
      setCamActive(true);
      setTimeout(() => {
        if (videoRef.current) {
          videoRef.current.srcObject = stream;
          videoRef.current.play().catch(() => {});
        }
      }, 60);
    } catch {
      setErr('Webcam unavailable or permission denied. Upload a QR screenshot/image instead.');
    }
  };

  useEffect(() => {
    if (!camActive) return;
    const timer = window.setInterval(async () => {
      if (!videoRef.current) return;
      const decoded = decodeQrFromVideoFrame(videoRef.current);
      if (decoded) {
        stopCamera();
        try {
          const res = await api.importServersText(decoded, group);
          if (res.servers.length > 0) {
            onImported(res.servers.length, res.warnings);
            onClose();
          } else {
            setErr('Scanned QR did not match any supported VPN format.');
          }
        } catch (ex) {
          setErr(String(ex));
        }
      }
    }, 350);
    return () => window.clearInterval(timer);
  }, [camActive, group]);

  return (
    <div class="modal-backdrop" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <div class="modal-box">
        <div class="row-between" style="margin-bottom:12px">
          <h3 style="color:var(--gold-200)">Import Servers</h3>
          <button class="icon-btn" onClick={onClose}>✕</button>
        </div>

        <div class="row" style="margin-bottom:12px">
          <button class={`btn btn-sm ${tab === 'clipboard' ? 'btn-gold' : ''}`} onClick={() => { stopCamera(); setTab('clipboard'); }}>
            📋 Clipboard / Text
          </button>
          <button class={`btn btn-sm ${tab === 'file' ? 'btn-gold' : ''}`} onClick={() => { stopCamera(); setTab('file'); }}>
            📄 Config File
          </button>
          <button class={`btn btn-sm ${tab === 'qr' ? 'btn-gold' : ''}`} onClick={() => setTab('qr')}>
            📷 QR Code
          </button>
        </div>

        <div style="margin-bottom:10px">
          <label class="field-label">Target Group Name</label>
          <input class="input" value={group} onInput={(e) => setGroup((e.target as HTMLInputElement).value)} />
        </div>

        {err && <div class="alert-banner error" style="margin-bottom:10px">{err}</div>}

        {tab === 'clipboard' && (
          <div class="col">
            <div class="row-between">
              <span style="font-size:11.5px;color:var(--text-secondary)">
                Supports VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, WireGuard (.conf/URI), SOCKS5, HTTP/HTTPS, SSH, Base64, sing-box/Xray JSON, and Clash YAML.
              </span>
              <button class="btn btn-sm" onClick={handlePasteClipboard}>Paste Clipboard</button>
            </div>
            <textarea
              class="textarea mono"
              style="min-height:150px"
              autoFocus
              placeholder="vless://... or paste multi-line links / JSON / YAML / WireGuard .conf"
              value={text}
              onInput={(e) => setText((e.target as HTMLTextAreaElement).value)}
            />
            <div class="modal-footer">
              <button class="btn" onClick={onClose}>Cancel</button>
              <button class="btn btn-gold" onClick={handleImportText} disabled={busy}>
                {busy ? 'Importing...' : 'Import Servers'}
              </button>
            </div>
          </div>
        )}

        {tab === 'file' && (
          <div class="col">
            <p style="color:var(--text-secondary);font-size:12px">
              Select a `.json` (sing-box / Xray), `.yaml` (Clash), `.conf` (WireGuard), or `.txt` URI list file.
            </p>
            <input type="file" accept=".json,.yaml,.yml,.conf,.txt" onChange={handleConfigFile} class="input" />
            <div class="modal-footer">
              <button class="btn" onClick={onClose}>Close</button>
            </div>
          </div>
        )}

        {tab === 'qr' && (
          <div class="col">
            <p style="color:var(--text-secondary);font-size:12px">
              Decode a QR code from an image/screenshot file locally (no external uploads), or scan using your webcam.
            </p>
            <div class="row">
              <label class="btn btn-gold" style="cursor:pointer">
                🖼 Choose QR Image
                <input type="file" accept="image/*" style="display:none" onChange={handleQrImage} />
              </label>
              {!camActive ? (
                <button class="btn" onClick={startWebcamQr}>📷 Scan with Webcam</button>
              ) : (
                <button class="btn btn-danger" onClick={stopCamera}>Stop Webcam</button>
              )}
            </div>
            {camActive && (
              <video
                ref={videoRef}
                muted
                playsInline
                style="width:100%;max-height:240px;border-radius:10px;border:1px solid var(--gold-border);background:#000"
              />
            )}
            <div class="modal-footer">
              <button class="btn" onClick={onClose}>Close</button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
