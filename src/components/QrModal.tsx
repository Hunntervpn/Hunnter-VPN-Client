import { useEffect, useState } from 'preact/hooks';
import { generateQrDataUrl } from '../lib/qr';

interface Props {
  serverName: string;
  uri: string;
  onClose: () => void;
}

export function QrModal({ serverName, uri, onClose }: Props) {
  const [dataUrl, setDataUrl] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    generateQrDataUrl(uri)
      .then(setDataUrl)
      .catch(() => setDataUrl(null));
  }, [uri]);

  const handleCopy = async () => {
    await navigator.clipboard.writeText(uri);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div class="modal-backdrop" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <div class="modal-box" style="width:min(420px,92vw);text-align:center">
        <div class="row-between" style="margin-bottom:10px">
          <h3 style="color:var(--gold-200)">Share QR Code</h3>
          <button class="icon-btn" onClick={onClose}>✕</button>
        </div>
        <div style="font-weight:700;margin-bottom:10px">{serverName}</div>
        {dataUrl ? (
          <img
            src={dataUrl}
            alt="Server QR Code"
            style="width:236px;height:236px;border-radius:12px;border:2px solid var(--gold-400);margin:0 auto 10px"
          />
        ) : (
          <div style="padding:36px;color:var(--text-muted)">Generating QR code...</div>
        )}
        <div class="alert-banner" style="font-size:11px;text-align:start;margin-bottom:10px">
          <span>🔒 This QR code and URI contain server credentials. Share only with trusted devices.</span>
        </div>
        <input class="input mono" readOnly value={uri} style="font-size:11px;margin-bottom:10px" />
        <div class="row" style="justify-content:center">
          <button class="btn btn-gold" onClick={handleCopy}>
            {copied ? '✓ Copied!' : '📋 Copy Share Link'}
          </button>
          <button class="btn" onClick={onClose}>Close</button>
        </div>
      </div>
    </div>
  );
}
