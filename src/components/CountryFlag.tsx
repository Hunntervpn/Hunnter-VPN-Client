/**
 * Crisp rectangular rounded SVG country flags (avoids Windows' broken 2-letter text emoji flags).
 * Dynamically supports global ISO-3166 alpha-2 codes with rich vector flags + clean fallback badge.
 */
export function CountryFlag({
  code,
  width = 38,
  height = 26,
}: {
  code: string | null | undefined;
  width?: number;
  height?: number;
}) {
  const cc = (code || '').trim().toUpperCase();
  const style = `width:${width}px;height:${height}px;border-radius:5px;overflow:hidden;flex-shrink:0;box-shadow:0 2px 8px rgba(0,0,0,0.45);border:1px solid rgba(255,255,255,0.16);display:block`;

  switch (cc) {
    case 'IR':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#239F40" />
          <rect y="8" width="36" height="8" fill="#FFFFFF" />
          <rect y="16" width="36" height="8" fill="#DA0000" />
          <circle cx="18" cy="12" r="2.2" fill="none" stroke="#DA0000" strokeWidth="1.2" />
          <path d="M18 9.6v4.8" stroke="#DA0000" strokeWidth="1.1" />
        </svg>
      );
    case 'US':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          {[0, 2, 4, 6, 8, 10, 12].map((i) => (
            <rect key={i} y={i * 1.85} width="36" height="1.85" fill="#B22234" />
          ))}
          <rect width="16" height="13" fill="#3C3B6E" />
          <g fill="#FFFFFF" opacity="0.9">
            {[2.2, 5.2, 8.2, 11.2, 14].map((x) =>
              [2.2, 5.4, 8.6, 11.2].map((y) => <circle key={`${x}-${y}`} cx={x} cy={y} r="0.65" />)
            )}
          </g>
        </svg>
      );
    case 'DE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#111111" />
          <rect y="8" width="36" height="8" fill="#DD0000" />
          <rect y="16" width="36" height="8" fill="#FFCE00" />
        </svg>
      );
    case 'NL':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#AE1C28" />
          <rect y="8" width="36" height="8" fill="#FFFFFF" />
          <rect y="16" width="36" height="8" fill="#21468B" />
        </svg>
      );
    case 'GB':
    case 'UK':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#012169" />
          <path d="M0,0 L36,24 M36,0 L0,24" stroke="#FFF" strokeWidth="4.5" />
          <path d="M0,0 L36,24 M36,0 L0,24" stroke="#C8102E" strokeWidth="2.2" />
          <path d="M18,0 V24 M0,12 H36" stroke="#FFF" strokeWidth="6.5" />
          <path d="M18,0 V24 M0,12 H36" stroke="#C8102E" strokeWidth="3.6" />
        </svg>
      );
    case 'FR':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="12" height="24" fill="#002395" />
          <rect x="12" width="12" height="24" fill="#FFFFFF" />
          <rect x="24" width="12" height="24" fill="#ED2939" />
        </svg>
      );
    case 'TR':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#E30A17" />
          <circle cx="15" cy="12" r="5.5" fill="#FFFFFF" />
          <circle cx="16.5" cy="12" r="4.4" fill="#E30A17" />
          <polygon points="22,12 24.5,12.8 23,10.7 23,13.3 24.5,11.2" fill="#FFFFFF" />
        </svg>
      );
    case 'AE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect x="9" width="27" height="8" fill="#00732F" />
          <rect x="9" y="8" width="27" height="8" fill="#FFFFFF" />
          <rect x="9" y="16" width="27" height="8" fill="#111111" />
          <rect width="9" height="24" fill="#FF0000" />
        </svg>
      );
    case 'FI':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          <rect x="10" width="5.5" height="24" fill="#003580" />
          <rect y="9.2" width="36" height="5.5" fill="#003580" />
        </svg>
      );
    case 'SE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#006AA7" />
          <rect x="10" width="5" height="24" fill="#FECC00" />
          <rect y="9.5" width="36" height="5" fill="#FECC00" />
        </svg>
      );
    case 'CH':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#D52B1E" />
          <rect x="15.5" y="5" width="5" height="14" fill="#FFFFFF" />
          <rect x="11" y="9.5" width="14" height="5" fill="#FFFFFF" />
        </svg>
      );
    case 'CA':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="9" height="24" fill="#FF0000" />
          <rect x="9" width="18" height="24" fill="#FFFFFF" />
          <rect x="27" width="9" height="24" fill="#FF0000" />
          <polygon points="18,6 20,11 23,10 21,14 23,15 19,16 18,19 17,16 13,15 15,14 13,10 16,11" fill="#FF0000" />
        </svg>
      );
    case 'SG':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="12" fill="#EF3340" />
          <rect y="12" width="36" height="12" fill="#FFFFFF" />
          <circle cx="9" cy="6" r="3.8" fill="#FFFFFF" />
          <circle cx="10.4" cy="6" r="3.2" fill="#EF3340" />
        </svg>
      );
    case 'JP':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          <circle cx="18" cy="12" r="6" fill="#BC002D" />
        </svg>
      );
    case 'RU':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#FFFFFF" />
          <rect y="8" width="36" height="8" fill="#0039A6" />
          <rect y="16" width="36" height="8" fill="#D52B1E" />
        </svg>
      );
    case 'IT':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="12" height="24" fill="#009246" />
          <rect x="12" width="12" height="24" fill="#FFFFFF" />
          <rect x="24" width="12" height="24" fill="#CE2B37" />
        </svg>
      );
    case 'PL':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="12" fill="#FFFFFF" />
          <rect y="12" width="36" height="12" fill="#DC143C" />
        </svg>
      );
    case 'AT':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#ED2939" />
          <rect y="8" width="36" height="8" fill="#FFFFFF" />
          <rect y="16" width="36" height="8" fill="#ED2939" />
        </svg>
      );
    case 'ES':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="6" fill="#AA151B" />
          <rect y="6" width="36" height="12" fill="#F1BF00" />
          <rect y="18" width="36" height="6" fill="#AA151B" />
        </svg>
      );
    case 'UA':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="12" fill="#005BBB" />
          <rect y="12" width="36" height="12" fill="#FFD500" />
        </svg>
      );
    case 'BE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="12" height="24" fill="#111111" />
          <rect x="12" width="12" height="24" fill="#FDDA24" />
          <rect x="24" width="12" height="24" fill="#EF3340" />
        </svg>
      );
    case 'RO':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="12" height="24" fill="#002B7F" />
          <rect x="12" width="12" height="24" fill="#FCD116" />
          <rect x="24" width="12" height="24" fill="#CE1126" />
        </svg>
      );
    case 'NO':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#BA0C2F" />
          <rect x="9" width="6" height="24" fill="#FFFFFF" />
          <rect y="9" width="36" height="6" fill="#FFFFFF" />
          <rect x="10.5" width="3" height="24" fill="#00205B" />
          <rect y="10.5" width="36" height="3" fill="#00205B" />
        </svg>
      );
    case 'IN':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#FF9933" />
          <rect y="8" width="36" height="8" fill="#FFFFFF" />
          <rect y="16" width="36" height="8" fill="#138808" />
          <circle cx="18" cy="12" r="2.6" fill="none" stroke="#000080" strokeWidth="1" />
        </svg>
      );
    case 'BR':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#009C3B" />
          <polygon points="18,3 32,12 18,21 4,12" fill="#FFDF00" />
          <circle cx="18" cy="12" r="4.5" fill="#002776" />
        </svg>
      );
    case 'AU':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#00008B" />
          <rect width="16" height="11" fill="#012169" />
          <path d="M8,0 V11 M0,5.5 H16" stroke="#FFF" strokeWidth="3" />
          <path d="M8,0 V11 M0,5.5 H16" stroke="#C8102E" strokeWidth="1.6" />
          <circle cx="26" cy="8" r="1.4" fill="#FFF" />
          <circle cx="29" cy="14" r="1.3" fill="#FFF" />
          <circle cx="23" cy="16" r="1.5" fill="#FFF" />
          <circle cx="9" cy="18" r="2" fill="#FFF" />
        </svg>
      );
    case 'KR':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          <circle cx="18" cy="12" r="5.5" fill="#C60C30" />
          <path d="M12.5 12a5.5 5.5 0 0 0 11 0 2.75 2.75 0 0 1-5.5 0 2.75 2.75 0 0 0-5.5 0Z" fill="#003478" />
        </svg>
      );
    case 'HK':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#DE2910" />
          <circle cx="18" cy="12" r="4.5" fill="none" stroke="#FFFFFF" strokeWidth="1.6" strokeDasharray="3 2" />
        </svg>
      );
    case 'CZ':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="12" fill="#FFFFFF" />
          <rect y="12" width="36" height="12" fill="#D7141A" />
          <polygon points="0,0 18,12 0,24" fill="#11457E" />
        </svg>
      );
    case 'IE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="12" height="24" fill="#169B62" />
          <rect x="12" width="12" height="24" fill="#FFFFFF" />
          <rect x="24" width="12" height="24" fill="#FF883E" />
        </svg>
      );
    case 'DK':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#C60C30" />
          <rect x="10" width="4" height="24" fill="#FFFFFF" />
          <rect y="10" width="36" height="4" fill="#FFFFFF" />
        </svg>
      );
    case 'PT':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="14" height="24" fill="#006600" />
          <rect x="14" width="22" height="24" fill="#FF0000" />
          <circle cx="14" cy="12" r="4.2" fill="#FFCC00" />
        </svg>
      );
    case 'BG':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#FFFFFF" />
          <rect y="8" width="36" height="8" fill="#00966E" />
          <rect y="16" width="36" height="8" fill="#D62612" />
        </svg>
      );
    case 'HU':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#CE2939" />
          <rect y="8" width="36" height="8" fill="#FFFFFF" />
          <rect y="16" width="36" height="8" fill="#477050" />
        </svg>
      );
    case 'GR':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#0D5EAF" />
          {[1, 3, 5, 7].map((i) => (
            <rect key={i} y={i * 2.66} width="36" height="2.66" fill="#FFFFFF" />
          ))}
          <rect width="13" height="13.3" fill="#0D5EAF" />
          <rect x="5.2" width="2.6" height="13.3" fill="#FFFFFF" />
          <rect y="5.3" width="13" height="2.6" fill="#FFFFFF" />
        </svg>
      );
    case 'TW':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FE0000" />
          <rect width="18" height="12" fill="#000095" />
          <circle cx="9" cy="6" r="3" fill="#FFFFFF" />
        </svg>
      );
    case 'AM':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#D90012" />
          <rect y="8" width="36" height="8" fill="#0033A0" />
          <rect y="16" width="36" height="8" fill="#F2A800" />
        </svg>
      );
    case 'AZ':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#00B5E2" />
          <rect y="8" width="36" height="8" fill="#EF3340" />
          <rect y="16" width="36" height="8" fill="#509E2F" />
          <circle cx="18" cy="12" r="2.6" fill="#FFFFFF" />
        </svg>
      );
    case 'GE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          <rect x="15.5" width="5" height="24" fill="#FF0000" />
          <rect y="9.5" width="36" height="5" fill="#FF0000" />
        </svg>
      );
    case 'KZ':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#00AFCA" />
          <circle cx="18" cy="11" r="4" fill="#FEC50C" />
        </svg>
      );
    case 'IL':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          <rect y="3" width="36" height="3" fill="#0038B8" />
          <rect y="18" width="36" height="3" fill="#0038B8" />
          <polygon points="18,7 22,15 14,15" fill="none" stroke="#0038B8" strokeWidth="1.2" />
          <polygon points="18,17 22,9 14,9" fill="none" stroke="#0038B8" strokeWidth="1.2" />
        </svg>
      );
    case 'MX':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="12" height="24" fill="#006847" />
          <rect x="12" width="12" height="24" fill="#FFFFFF" />
          <rect x="24" width="12" height="24" fill="#CE1126" />
          <circle cx="18" cy="12" r="2.2" fill="#8B5A2B" />
        </svg>
      );
    case 'LU':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#ED2939" />
          <rect y="8" width="36" height="8" fill="#FFFFFF" />
          <rect y="16" width="36" height="8" fill="#00A1DE" />
        </svg>
      );
    case 'EE':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#0072CE" />
          <rect y="8" width="36" height="8" fill="#111111" />
          <rect y="16" width="36" height="8" fill="#FFFFFF" />
        </svg>
      );
    case 'LV':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#9E3039" />
          <rect y="9.6" width="36" height="4.8" fill="#FFFFFF" />
        </svg>
      );
    case 'LT':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="8" fill="#FDB913" />
          <rect y="8" width="36" height="8" fill="#006A44" />
          <rect y="16" width="36" height="8" fill="#C1272D" />
        </svg>
      );
    case 'VN':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#DA251D" />
          <polygon points="18,6 19.8,11 25,11 20.8,14 22.4,19 18,16 13.6,19 15.2,14 11,11 16.2,11" fill="#FFFF00" />
        </svg>
      );
    case 'ID':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="12" fill="#CE1126" />
          <rect y="12" width="36" height="12" fill="#FFFFFF" />
        </svg>
      );
    case 'TH':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="4" fill="#A51931" />
          <rect y="4" width="36" height="4" fill="#FFFFFF" />
          <rect y="8" width="36" height="8" fill="#2D2A4A" />
          <rect y="16" width="36" height="4" fill="#FFFFFF" />
          <rect y="20" width="36" height="4" fill="#A51931" />
        </svg>
      );
    case 'MY':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="24" fill="#FFFFFF" />
          {[0, 2, 4, 6, 8, 10].map((i) => (
            <rect key={i} y={i * 2} width="36" height="2" fill="#CC0001" />
          ))}
          <rect width="18" height="13" fill="#010066" />
          <circle cx="8" cy="6.5" r="3.6" fill="#FFCC00" />
          <circle cx="9.4" cy="6.5" r="3" fill="#010066" />
        </svg>
      );
    case 'ZA':
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <rect width="36" height="12" fill="#E03C31" />
          <rect y="12" width="36" height="12" fill="#001489" />
          <path d="M0,0 L16,12 L0,24 M16,12 H36" stroke="#007749" strokeWidth="5" fill="none" />
          <polygon points="0,3 11,12 0,21" fill="#111111" />
        </svg>
      );
    default:
      return (
        <svg viewBox="0 0 36 24" style={style}>
          <defs>
            <linearGradient id="flagFallback" x1="0" y1="0" x2="36" y2="24" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stopColor="#0d2238" />
              <stop offset="100%" stopColor="#060d18" />
            </linearGradient>
          </defs>
          <rect width="36" height="24" fill="url(#flagFallback)" />
          <text
            x="18"
            y="15.5"
            textAnchor="middle"
            fill="#00f0e0"
            fontSize="10"
            fontWeight="700"
            fontFamily="Segoe UI, sans-serif"
          >
            {cc || '??'}
          </text>
        </svg>
      );
  }
}
