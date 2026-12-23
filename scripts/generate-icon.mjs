import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync } from "node:zlib";

const __dirname = dirname(fileURLToPath(import.meta.url));
const outPath = resolve(__dirname, "../assets/icon.png");

const SIZE = 512;
const raw = Buffer.alloc(SIZE * (SIZE * 4 + 1));

function clamp(v, min, max) {
  return Math.max(min, Math.min(max, v));
}

function smoothstep(edge0, edge1, x) {
  const t = clamp((x - edge0) / (edge1 - edge0), 0, 1);
  return t * t * (3 - 2 * t);
}

function sdRoundedBox(px, py, bx, by, r) {
  const qx = Math.abs(px) - bx + r;
  const qy = Math.abs(py) - by + r;
  return (
    Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) +
    Math.min(Math.max(qx, qy), 0) -
    r
  );
}

function sdSegment(px, py, ax, ay, bx, by) {
  const pax = px - ax;
  const pay = py - ay;
  const bax = bx - ax;
  const bay = by - ay;
  const h = clamp((pax * bax + pay * bay) / (bax * bax + bay * bay), 0, 1);
  return Math.hypot(pax - bax * h, pay - bay * h);
}

function blend(dst, sr, sg, sb, sa) {
  const a = clamp(sa, 0, 1);
  const inv = 1 - a;
  dst[0] = sr * a + dst[0] * inv;
  dst[1] = sg * a + dst[1] * inv;
  dst[2] = sb * a + dst[2] * inv;
  dst[3] = a + dst[3] * inv;
}

for (let y = 0; y < SIZE; y++) {
  const rowOffset = y * (SIZE * 4 + 1);
  raw[rowOffset] = 0; // filter none
  for (let x = 0; x < SIZE; x++) {
    // Normalized coordinates in [-1, 1]
    const nx = ((x + 0.5) / SIZE) * 2 - 1;
    const ny = ((y + 0.5) / SIZE) * 2 - 1;
    const px = [0, 0, 0, 0];

    // App squircle background
    const bgDist = sdRoundedBox(nx, ny, 0.88, 0.88, 0.24);
    const bgAlpha = 1 - smoothstep(-0.008, 0.008, bgDist);
    if (bgAlpha > 0) {
      const grad = clamp((nx + ny + 2) / 4, 0, 1);
      const r = 12 + grad * 16;
      const g = 16 + grad * 18;
      const b = 34 + grad * 28;
      blend(px, r, g, b, bgAlpha);

      // Subtle cyan-violet ambient glow
      const glow = Math.exp(-((nx + 0.25) ** 2 + (ny + 0.15) ** 2) * 2.6);
      blend(px, 56, 189, 248, glow * 0.22 * bgAlpha);
      const glow2 = Math.exp(-((nx - 0.35) ** 2 + (ny - 0.25) ** 2) * 2.8);
      blend(px, 168, 85, 247, glow2 * 0.24 * bgAlpha);
    }

    // TV antennas
    const antL = sdSegment(nx, ny, -0.14, -0.34, -0.36, -0.62) - 0.032;
    const antR = sdSegment(nx, ny, 0.14, -0.34, 0.36, -0.62) - 0.032;
    const antAlpha = 1 - smoothstep(-0.008, 0.008, Math.min(antL, antR));
    if (antAlpha > 0) {
      blend(px, 56, 189, 248, antAlpha);
    }

    // TV outer shell with neon border
    const tvOuter = sdRoundedBox(nx, ny - 0.06, 0.62, 0.46, 0.14);
    const tvInner = sdRoundedBox(nx, ny - 0.06, 0.55, 0.39, 0.09);
    const borderAlpha = 1 - smoothstep(-0.008, 0.008, tvOuter);
    if (borderAlpha > 0) {
      const t = clamp((nx + 0.62) / 1.24, 0, 1);
      blend(px, 56 + t * 112, 189 - t * 104, 248, borderAlpha);
    }
    const screenAlpha = 1 - smoothstep(-0.008, 0.008, tvInner);
    if (screenAlpha > 0) {
      blend(px, 9, 13, 24, screenAlpha);
    }

    // Cute ghost silhouette inside TV screen
    const gx = nx;
    const gy = ny - 0.06;
    const headDist = Math.hypot(gx, gy + 0.05) - 0.20;
    const bodyDist = sdRoundedBox(gx, gy - 0.05, 0.20, 0.17, 0.04);
    let ghostDist = Math.min(headDist, bodyDist);
    // Wavy bottom cutouts
    if (gy > 0.10) {
      const wave = 0.21 + 0.038 * Math.cos(gx * 24.0);
      ghostDist = Math.max(ghostDist, gy - wave);
    }
    const ghostAlpha = 1 - smoothstep(-0.008, 0.008, ghostDist);
    if (ghostAlpha > 0) {
      blend(px, 236, 248, 255, ghostAlpha * 0.96);
    }

    // Ghost glowing eyes
    const eyeL = Math.hypot((gx + 0.07) * 1.15, gy + 0.04) - 0.034;
    const eyeR = Math.hypot((gx - 0.07) * 1.15, gy + 0.04) - 0.034;
    const eyeAlpha = 1 - smoothstep(-0.006, 0.006, Math.min(eyeL, eyeR));
    if (eyeAlpha > 0) {
      blend(px, 14, 165, 233, eyeAlpha);
    }

    const idx = rowOffset + 1 + x * 4;
    raw[idx] = Math.round(clamp(px[0], 0, 255));
    raw[idx + 1] = Math.round(clamp(px[1], 0, 255));
    raw[idx + 2] = Math.round(clamp(px[2], 0, 255));
    raw[idx + 3] = Math.round(clamp(px[3] * 255, 0, 255));
  }
}

// CRC32 for PNG chunks
const crcTable = new Uint32Array(256);
for (let n = 0; n < 256; n++) {
  let c = n;
  for (let k = 0; k < 8; k++) {
    c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  }
  crcTable[n] = c >>> 0;
}

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, "ascii");
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([len, typeBuf, data, crcBuf]);
}

const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(SIZE, 0);
ihdr.writeUInt32BE(SIZE, 4);
ihdr[8] = 8; // bit depth
ihdr[9] = 6; // RGBA
ihdr[10] = 0;
ihdr[11] = 0;
ihdr[12] = 0;

const png = Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
  chunk("IHDR", ihdr),
  chunk("IDAT", deflateSync(raw, { level: 9 })),
  chunk("IEND", Buffer.alloc(0)),
]);

mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, png);
console.log(`[ghost-tv] Generated ${outPath} (${png.length} bytes)`);
