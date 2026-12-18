'use strict';

const rand = (arr) => arr[Math.floor(Math.random() * arr.length)];

function shade(hex, p) {
  const n = parseInt(hex.slice(1), 16);
  let r = n >> 16, g = (n >> 8) & 255, b = n & 255;
  const t = p < 0 ? 0 : 255, a = Math.abs(p);
  r = Math.round(r + (t - r) * a);
  g = Math.round(g + (t - g) * a);
  b = Math.round(b + (t - b) * a);
  return `rgb(${r},${g},${b})`;
}

const SKINS = ['#ffe3d0', '#fdd8b8', '#f3c39c', '#e8ad83', '#d2956b', '#b97a4e', '#96593a', '#7a4630'];
const HAIRS = ['#2b2b3a', '#3f3351', '#5d4037', '#8d5524', '#c98a3d', '#f0c75e', '#f5f0e6', '#bcd4e6', '#8ecae6', '#ff8fab', '#c77dff', '#70e000', '#ff5d8f', '#00b4d8'];
const IRIS = ['#5aa9e6', '#8ecae6', '#70e000', '#f0c75e', '#ff5d8f', '#c77dff', '#00b4d8', '#ef476f'];
const CLOTHES = ['#ff5d8f', '#5aa9e6', '#70e000', '#f0c75e', '#c77dff', '#00b4d8', '#ef476f', '#ff8fab', '#40916c'];

function bgSVG() {
  const kind = rand(['gradient', 'dots', 'sunset', 'stripes', 'plain']);
  const h = Math.floor(Math.random() * 360);
  const c1 = `hsl(${h},70%,78%)`, c2 = `hsl(${(h + 50) % 360},75%,66%)`;
  if (kind === 'gradient') {
    return `<defs><linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${c1}"/><stop offset="1" stop-color="${c2}"/></linearGradient></defs><rect width="400" height="520" fill="url(#bg)"/>`;
  }
  if (kind === 'dots') {
    let d = '';
    for (let x = 20; x < 400; x += 44) for (let y = 20; y < 520; y += 44)
      d += `<circle cx="${x + (y % 88 ? 22 : 0)}" cy="${y}" r="7" fill="${c2}" opacity="0.5"/>`;
    return `<rect width="400" height="520" fill="${c1}"/>${d}`;
  }
  if (kind === 'sunset') {
    return `<defs><linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffd6a5"/><stop offset="0.6" stop-color="#ffadad"/><stop offset="1" stop-color="#ffc6ff"/></linearGradient></defs><rect width="400" height="520" fill="url(#bg)"/><circle cx="200" cy="330" r="120" fill="#fff7ae" opacity="0.55"/>`;
  }
  if (kind === 'stripes') {
    let s = '';
    for (let i = -6; i < 14; i++)
      s += `<rect x="${i * 42}" y="-40" width="18" height="640" fill="${c2}" opacity="0.35" transform="rotate(18 ${i * 42} 260)"/>`;
    return `<rect width="400" height="520" fill="${c1}"/>${s}`;
  }
  return `<rect width="400" height="520" fill="${c1}"/>`;
}

function hairSVG(style, hc) {
  const dark = shade(hc, -0.25), light = shade(hc, 0.22);
  const cap = (bottom) => `<path d="M108 200 Q100 88 200 86 Q300 88 292 200 ${bottom}" fill="${hc}"/>`;
  const sideLocks = `<path d="M108 190 Q98 245 112 272 Q124 244 122 205 Z" fill="${hc}"/><path d="M292 190 Q302 245 288 272 Q276 244 278 205 Z" fill="${hc}"/>`;
  switch (style) {
    case 'fringe':
      return {
        name: 'Poni Belah',
        back: '',
        front: cap('Q285 165 262 178 Q244 130 218 152 Q200 136 182 152 Q156 130 138 178 Q115 165 108 200 Z') + sideLocks
      };
    case 'twinTails':
      return {
        name: 'Twin Tails',
        back: `<ellipse cx="200" cy="185" rx="106" ry="100" fill="${hc}"/>
          <path d="M100 190 Q38 225 52 330 Q56 362 78 352 Q64 262 104 212 Z" fill="${hc}"/>
          <path d="M300 190 Q362 225 348 330 Q344 362 322 352 Q336 262 296 212 Z" fill="${hc}"/>
          <circle cx="97" cy="205" r="14" fill="${light}"/><circle cx="303" cy="205" r="14" fill="${light}"/>`,
        front: cap('Q284 162 258 176 Q240 132 214 150 Q200 134 186 150 Q160 132 142 176 Q116 162 108 200 Z') + sideLocks
      };
    case 'longStraight':
      return {
        name: 'Rambut Panjang',
        back: `<path d="M92 205 Q86 82 200 82 Q314 82 308 205 L316 425 Q200 448 84 425 Z" fill="${hc}"/>
          <path d="M92 205 Q86 82 200 82 Q314 82 308 205 L312 300 L88 300 Z" fill="${dark}" opacity="0.35"/>`,
        front: cap('Q282 160 255 175 Q236 130 212 150 Q200 133 188 150 Q164 130 145 175 Q118 160 108 200 Z') + sideLocks
      };
    case 'ponytail':
      return {
        name: 'Kuncir Kuda',
        back: `<path d="M292 165 Q360 185 350 305 Q345 348 318 338 Q340 235 282 205 Z" fill="${hc}"/>
          <circle cx="290" cy="172" r="15" fill="${light}"/>
          <path d="M104 195 Q96 90 200 88 Q304 90 296 195 Q286 150 200 150 Q114 150 104 195 Z" fill="${hc}"/>`,
        front: cap('Q280 158 250 172 Q232 128 210 148 Q198 132 186 150 Q158 132 140 176 Q116 160 108 200 Z') + sideLocks
      };
    case 'bob':
      return {
        name: 'Bob',
        back: `<path d="M100 205 Q94 82 200 82 Q306 82 300 205 Q300 262 272 270 L128 270 Q100 262 100 205 Z" fill="${hc}"/>`,
        front: cap('L292 200 L288 196 Q270 178 250 190 Q240 160 220 172 Q200 158 180 172 Q160 160 150 190 Q130 178 112 196 L108 200 Z') + sideLocks
      };
    case 'spiky':
      return {
        name: 'Rambut Jabrik',
        back: '',
        front: `<path d="M110 175 L122 105 L148 148 L168 88 L192 138 L212 84 L236 136 L262 96 L282 148 L292 168 Q300 88 200 86 Q100 88 110 175 Z" fill="${hc}"/>
          <path d="M108 195 Q100 100 200 96 Q300 100 292 195 Q280 158 252 168 Q236 140 212 158 Q198 142 184 158 Q160 140 144 168 Q118 158 108 195 Z" fill="${dark}" opacity="0.4"/>`
      };
    case 'messy':
      return {
        name: 'Berantakan',
        back: '',
        front: `<path d="M108 195 Q96 96 176 88 L188 62 L208 90 L224 58 L240 92 Q304 96 292 195 Q282 150 250 165 Q236 132 210 155 Q196 136 182 155 Q156 134 142 168 Q118 156 108 195 Z" fill="${hc}"/>`
      };
    case 'undercut':
      return {
        name: 'Undercut',
        back: '',
        front: `<path d="M112 190 Q108 96 200 92 Q292 96 288 190 Q276 148 244 158 Q228 122 204 142 Q188 126 172 146 Q140 140 130 172 Q120 172 112 190 Z" fill="${hc}"/>
          <path d="M126 120 Q170 92 240 100" stroke="${light}" stroke-width="6" fill="none" stroke-linecap="round"/>`
      };
  }
}

function eyesSVG(iris, style, lashes) {
  const stroke = '#2b2b3a';
  const open = (cx) => `
    <ellipse cx="${cx}" cy="222" rx="21" ry="27" fill="#fff"/>
    <circle cx="${cx}" cy="226" r="15" fill="${iris}"/>
    <circle cx="${cx}" cy="228" r="7" fill="#22222e"/>
    <circle cx="${cx - 6}" cy="214" r="5" fill="#fff"/>
    <circle cx="${cx + 7}" cy="237" r="3" fill="#fff" opacity="0.85"/>`;
  const lashLine = lashes ? `<path d="M136 202 Q158 188 180 200" stroke="${stroke}" stroke-width="4.5" fill="none" stroke-linecap="round"/>
    <path d="M264 202 Q242 188 220 200" stroke="${stroke}" stroke-width="4.5" fill="none" stroke-linecap="round"/>` : '';
  if (style === 'happy') {
    return `<path d="M140 226 Q158 206 176 226" stroke="${stroke}" stroke-width="5.5" fill="none" stroke-linecap="round"/>
      <path d="M224 226 Q242 206 260 226" stroke="${stroke}" stroke-width="5.5" fill="none" stroke-linecap="round"/>${lashLine}`;
  }
  if (style === 'wink') {
    return `${open(158)}<path d="M224 224 Q242 234 260 224" stroke="${stroke}" stroke-width="5.5" fill="none" stroke-linecap="round"/>${lashLine}`;
  }
  if (style === 'sparkle') {
    return `<ellipse cx="158" cy="222" rx="21" ry="27" fill="#fff"/><circle cx="158" cy="226" r="15" fill="${iris}"/><circle cx="158" cy="228" r="7" fill="#22222e"/>
      <path d="M158 210 L161 219 L170 220 L162 226 L165 235 L158 230 L151 235 L154 226 L146 220 L155 219 Z" fill="#fff"/>
      <ellipse cx="242" cy="222" rx="21" ry="27" fill="#fff"/><circle cx="242" cy="226" r="15" fill="${iris}"/><circle cx="242" cy="228" r="7" fill="#22222e"/>
      <path d="M242 210 L245 219 L254 220 L246 226 L249 235 L242 230 L235 235 L238 226 L230 220 L239 219 Z" fill="#fff"/>${lashLine}`;
  }
  return `${open(158)}${open(242)}${lashLine}`;
}

function mouthSVG(style) {
  const s = '#a34a5a';
  if (style === 'open') return `<path d="M186 258 Q200 276 214 258 Q200 268 186 258 Z" fill="${s}"/>`;
  if (style === 'cat') return `<path d="M188 258 Q194 265 200 259 Q206 265 212 258" stroke="${s}" stroke-width="4" fill="none" stroke-linecap="round"/>`;
  return `<path d="M188 258 Q200 270 212 258" stroke="${s}" stroke-width="4" fill="none" stroke-linecap="round"/>`;
}

function outfitSVG(style, cc, gender, skin) {
  const dark = shade(cc, -0.28), pants = rand(['#3a3a5c', '#4a4a68', '#2b2b3a', '#5d4037']);
  const arms = (sleeveLen) => `
    <rect x="116" y="300" width="26" height="115" rx="13" fill="${skin}"/>
    <rect x="258" y="300" width="26" height="115" rx="13" fill="${skin}"/>
    <rect x="116" y="300" width="26" height="${sleeveLen}" rx="13" fill="${cc}"/>
    <rect x="258" y="300" width="26" height="${sleeveLen}" rx="13" fill="${cc}"/>
    <circle cx="129" cy="420" r="11" fill="${skin}"/><circle cx="271" cy="420" r="11" fill="${skin}"/>`;
  const shoes = `<ellipse cx="172" cy="492" rx="20" ry="11" fill="#33334a"/><ellipse cx="228" cy="492" rx="20" ry="11" fill="#33334a"/>`;
  const torso = `<path d="M142 300 Q200 286 258 300 L266 402 Q200 416 134 402 Z" fill="${cc}"/>`;
  const pantsSVG = `<rect x="158" y="398" width="34" height="72" rx="12" fill="${pants}"/><rect x="208" y="398" width="34" height="72" rx="12" fill="${pants}"/>${shoes}`;
  const legsSkin = `<rect x="168" y="450" width="24" height="42" rx="10" fill="${skin}"/><rect x="208" y="450" width="24" height="42" rx="10" fill="${skin}"/>`;
  switch (style) {
    case 'hoodie':
      return {
        name: 'Hoodie',
        svg: pantsSVG + `<path d="M142 300 Q200 286 258 300 L266 402 Q200 416 134 402 Z" fill="${cc}"/>` +
          `<path d="M156 300 Q200 348 244 300 Q244 330 200 346 Q156 330 156 300 Z" fill="${dark}"/>` +
          `<path d="M188 340 L188 372 M212 340 L212 372" stroke="${shade(cc, 0.4)}" stroke-width="4" stroke-linecap="round"/>` +
          `<path d="M158 380 Q200 392 242 380" stroke="${dark}" stroke-width="4" fill="none"/>` +
          arms(80)
      };
    case 'seragam':
      if (gender === 'cewek') {
        return {
          name: 'Seragam Sailor',
          svg: `<path d="M142 300 Q200 286 258 300 L266 402 Q200 416 134 402 Z" fill="#fdfdff"/>` +
            `<path d="M152 298 L200 338 L248 298 L248 282 L152 282 Z" fill="#2b3a67"/>` +
            `<path d="M192 332 L200 348 L208 332 L200 326 Z" fill="#e63946"/><path d="M200 340 L200 356 M193 344 L207 344" stroke="#e63946" stroke-width="4"/>` +
            `<path d="M136 400 L264 400 L286 462 L114 462 Z" fill="#2b3a67"/>` +
            `<path d="M156 402 L146 460 M176 402 L172 460 M200 402 L200 460 M224 402 L228 460 M244 402 L254 460" stroke="${shade('#2b3a67', -0.3)}" stroke-width="3"/>` +
            legsSkin + shoes + arms(75)
        };
      }
      return {
        name: 'Seragam Sekolah',
        svg: pantsSVG + `<path d="M142 300 Q200 286 258 300 L266 402 Q200 416 134 402 Z" fill="#fdfdff"/>` +
          `<path d="M156 298 L200 334 L244 298 L244 282 L156 282 Z" fill="#2b3a67"/>` +
          `<path d="M194 328 L200 352 L206 328 Z" fill="#e63946"/>` +
          `<path d="M134 402 L266 402 L266 412 L134 412 Z" fill="${pants}"/>` +
          arms(102)
      };
    case 'kaos':
      return {
        name: 'Kaos',
        svg: pantsSVG + torso + `<path d="M180 300 Q200 316 220 300" stroke="${dark}" stroke-width="4" fill="none"/>` + arms(48)
      };
    case 'dress':
      return {
        name: 'Gaun',
        svg: `<path d="M142 300 Q200 286 258 300 L266 402 Q200 416 134 402 Z" fill="${cc}"/>` +
          `<path d="M136 400 L264 400 L288 466 L112 466 Z" fill="${cc}"/>` +
          `<path d="M150 402 Q200 416 250 402" stroke="${dark}" stroke-width="4" fill="none"/>` +
          `<path d="M164 292 L164 270 M236 292 L236 270" stroke="${cc}" stroke-width="8" stroke-linecap="round"/>` +
          `<circle cx="200" cy="428" r="5" fill="${shade(cc, 0.4)}"/><circle cx="176" cy="440" r="4" fill="${shade(cc, 0.4)}"/><circle cx="224" cy="440" r="4" fill="${shade(cc, 0.4)}"/>` +
          legsSkin + shoes + arms(38)
      };
    case 'jaket':
      return {
        name: 'Jaket',
        svg: pantsSVG + `<path d="M142 300 Q200 286 258 300 L266 402 Q200 416 134 402 Z" fill="${shade('#fdfdff', -0.15)}"/>` +
          `<path d="M142 300 L134 402 L172 402 L176 300 Z" fill="${cc}"/><path d="M258 300 L266 402 L228 402 L224 300 Z" fill="${cc}"/>` +
          `<path d="M200 300 L200 404" stroke="${dark}" stroke-width="4"/>` + arms(115)
      };
  }
}

function accessorySVG(kind, hc, skin) {
  if (kind === 'glasses') {
    return `<circle cx="158" cy="222" r="27" fill="rgba(255,255,255,0.15)" stroke="#33334a" stroke-width="4"/>
      <circle cx="242" cy="222" r="27" fill="rgba(255,255,255,0.15)" stroke="#33334a" stroke-width="4"/>
      <path d="M185 222 L215 222 M131 218 L108 210 M269 218 L292 210" stroke="#33334a" stroke-width="4" stroke-linecap="round"/>`;
  }
  if (kind === 'pin') {
    return `<g transform="rotate(-20 130 160)"><rect x="118" y="152" width="26" height="14" rx="7" fill="#ffd166"/></g>
      <circle cx="268" cy="150" r="8" fill="#ff5d8f"/><circle cx="268" cy="150" r="3.5" fill="#fff"/>`;
  }
  if (kind === 'catEars') {
    return `<path d="M124 118 L140 58 L178 102 Z" fill="${hc}"/><path d="M132 110 L141 76 L164 100 Z" fill="#ffb3c6"/>
      <path d="M276 118 L260 58 L222 102 Z" fill="${hc}"/><path d="M268 110 L259 76 L236 100 Z" fill="#ffb3c6"/>`;
  }
  return '';
}

let mode = 'acak';
let pickedHair = null;
let currentSVG = '';

function generate() {
  const gender = mode === 'acak' ? rand(['cewek', 'cowok']) : mode;
  const skin = rand(SKINS);
  const hc = pickedHair || rand(HAIRS);
  const iris = rand(IRIS);
  const hairPool = gender === 'cewek'
    ? ['twinTails', 'longStraight', 'ponytail', 'bob', 'fringe']
    : ['spiky', 'messy', 'undercut', 'bob'];
  const outfitPool = gender === 'cewek'
    ? ['seragam', 'dress', 'hoodie', 'kaos']
    : ['hoodie', 'kaos', 'seragam', 'jaket'];
  const hair = hairSVG(rand(hairPool), hc);
  const outfit = outfitSVG(rand(outfitPool), rand(CLOTHES), gender, skin);
  const eyeStyle = rand(['normal', 'normal', 'normal', 'happy', 'wink', 'sparkle']);
  const accPool = gender === 'cewek' ? ['none', 'none', 'pin', 'glasses', 'catEars'] : ['none', 'none', 'glasses', 'catEars'];
  const acc = rand(accPool);

  currentSVG = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 520">
    ${bgSVG()}
    ${hair.back}
    ${outfit.svg}
    <rect x="184" y="262" width="32" height="45" rx="12" fill="${shade(skin, -0.12)}"/>
    <ellipse cx="200" cy="195" rx="92" ry="88" fill="${skin}"/>
    <ellipse cx="111" cy="208" rx="10" ry="15" fill="${skin}"/>
    <ellipse cx="289" cy="208" rx="10" ry="15" fill="${skin}"/>
    <path d="M140 186 Q158 176 176 184" stroke="${shade(hc, -0.35)}" stroke-width="4" fill="none" stroke-linecap="round"/>
    <path d="M224 184 Q242 176 260 186" stroke="${shade(hc, -0.35)}" stroke-width="4" fill="none" stroke-linecap="round"/>
    ${eyesSVG(iris, eyeStyle, gender === 'cewek')}
    <ellipse cx="136" cy="248" rx="13" ry="7" fill="#ff9eb5" opacity="0.5"/>
    <ellipse cx="264" cy="248" rx="13" ry="7" fill="#ff9eb5" opacity="0.5"/>
    ${mouthSVG(rand(['smile', 'open', 'cat', 'smile']))}
    ${hair.front}
    ${accessorySVG(acc, hc, skin)}
  </svg>`;

  document.getElementById('stage').innerHTML = currentSVG;
  document.getElementById('caption').textContent =
    `${gender === 'cewek' ? '👩 Cewek' : '👦 Cowok'} · Rambut ${hair.name} · Outfit ${outfit.name}`;
}

function downloadPNG() {
  if (!currentSVG) return;
  const blob = new Blob([currentSVG], { type: 'image/svg+xml' });
  const url = URL.createObjectURL(blob);
  const img = new Image();
  img.onload = () => {
    const canvas = document.createElement('canvas');
    canvas.width = 800; canvas.height = 1040;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(img, 0, 0, 800, 1040);
    URL.revokeObjectURL(url);
    canvas.toBlob((b) => {
      const a = document.createElement('a');
      a.href = URL.createObjectURL(b);
      a.download = 'anime-avatar.png';
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    }, 'image/png');
  };
  img.src = url;
}

document.getElementById('modes').addEventListener('click', (e) => {
  const btn = e.target.closest('.mode');
  if (!btn) return;
  mode = btn.dataset.mode;
  document.querySelectorAll('.mode').forEach((b) => b.classList.toggle('active', b === btn));
  generate();
});

const swatchBox = document.getElementById('swatches');
const randomChip = document.createElement('button');
randomChip.className = 'swatch random active';
randomChip.textContent = '🎲';
randomChip.title = 'Warna acak';
randomChip.onclick = () => {
  pickedHair = null;
  swatchBox.querySelectorAll('.swatch').forEach((s) => s.classList.toggle('active', s === randomChip));
  generate();
};
swatchBox.appendChild(randomChip);
HAIRS.forEach((c) => {
  const b = document.createElement('button');
  b.className = 'swatch';
  b.style.background = c;
  b.title = c;
  b.onclick = () => {
    pickedHair = c;
    swatchBox.querySelectorAll('.swatch').forEach((s) => s.classList.toggle('active', s === b));
    generate();
  };
  swatchBox.appendChild(b);
});

document.getElementById('gen').onclick = generate;
document.getElementById('dl').onclick = downloadPNG;
generate();
