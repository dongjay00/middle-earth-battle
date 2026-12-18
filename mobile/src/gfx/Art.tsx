// An illustration filling a box like CSS object-fit: cover, tinted like the web cards:
// engravings are sepia-toned and multiplied into the parchment, paintings are gently aged.
import { memo } from 'react';
import { ColorMatrix, Group, Image, Rect, type SkImage } from '@shopify/react-native-skia';
import { focal } from './geometry';

// sepia(t) then contrast(c) then brightness(b), as 4×5 colour matrices (rows r,g,b,a)
function sepia(t: number) {
  const m = [
    0.393 + 0.607 * (1 - t), 0.769 - 0.769 * (1 - t), 0.189 - 0.189 * (1 - t), 0, 0,
    0.349 - 0.349 * (1 - t), 0.686 + 0.314 * (1 - t), 0.168 - 0.168 * (1 - t), 0, 0,
    0.272 - 0.272 * (1 - t), 0.534 - 0.534 * (1 - t), 0.131 + 0.869 * (1 - t), 0, 0,
    0, 0, 0, 1, 0,
  ];
  return m;
}
function mul(a: number[], b: number[]) {
  // compose 4×5 matrices: result = a ∘ b (apply b first)
  const out = new Array(20).fill(0);
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 5; c++) {
      let v = c === 4 ? a[r * 5 + 4] : 0;
      for (let k = 0; k < 4; k++) v += a[r * 5 + k] * (c === 4 ? b[k * 5 + 4] : b[k * 5 + c]);
      out[r * 5 + c] = v;
    }
  }
  return out;
}
const contrast = (c: number) => { const o = 0.5 * (1 - c); return [c, 0, 0, 0, o, 0, c, 0, 0, o, 0, 0, c, 0, o, 0, 0, 0, 1, 0]; };
const brightness = (b: number) => [b, 0, 0, 0, 0, 0, b, 0, 0, 0, 0, 0, b, 0, 0, 0, 0, 0, 1, 0];
const saturate = (s: number) => {
  const r = 0.213, g = 0.715, b = 0.072;
  return [
    r + (1 - r) * s, g - g * s, b - b * s, 0, 0,
    r - r * s, g + (1 - g) * s, b - b * s, 0, 0,
    r - r * s, g - g * s, b + (1 - b) * s, 0, 0,
    0, 0, 0, 1, 0,
  ];
};
export const MONO_MATRIX = mul(brightness(1.04), mul(contrast(1.18), sepia(0.6)));
export const COLOR_MATRIX = mul(contrast(1.06), mul(saturate(0.85), sepia(0.2)));

export const Art = memo(function Art({ image, x, y, width, height, pos, mono, ground = '#e2cc9c' }: {
  image: SkImage | null; x: number; y: number; width: number; height: number; pos?: string; mono?: boolean; ground?: string;
}) {
  if (!image) return <Rect x={x} y={y} width={width} height={height} color={ground} />;
  const iw = image.width(), ih = image.height();
  const s = Math.max(width / iw, height / ih);
  const dw = iw * s, dh = ih * s;
  const [fx, fy] = focal(pos);
  const ix = x - (dw - width) * fx, iy = y - (dh - height) * fy;
  return (
    <Group>
      <Rect x={x} y={y} width={width} height={height} color={ground} />
      <Image image={image} x={ix} y={iy} width={dw} height={dh} fit="fill" blendMode={mono ? 'multiply' : 'srcOver'}>
        <ColorMatrix matrix={mono ? MONO_MATRIX : COLOR_MATRIX} />
      </Image>
    </Group>
  );
});
