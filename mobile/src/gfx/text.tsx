// Text on the Skia canvas: Korean serif (Nanum Myeongjo) for words, Cinzel for numbers.
// Paragraphs are immutable once laid out, so they are cached by their full spec.
import { memo } from 'react';
import {
  Group, Paragraph, Skia, TextAlign, PaintStyle, StrokeJoin,
  type SkParagraph, type SkTypefaceFontProvider,
} from '@shopify/react-native-skia';

let FM: SkTypefaceFontProvider | null = null;
const cache = new Map<string, SkParagraph>();
export function setFontProvider(fm: SkTypefaceFontProvider) {
  if (FM !== fm) { FM = fm; cache.clear(); }
}

export const FONT_SOURCES = {
  Myeongjo: [
    require('../../assets/fonts/NanumMyeongjo-Regular.ttf'),
    require('../../assets/fonts/NanumMyeongjo-Bold.ttf'),
    require('../../assets/fonts/NanumMyeongjo-ExtraBold.ttf'),
  ],
  Cinzel: [require('../../assets/fonts/Cinzel.ttf')],
};

export interface TextSpec {
  text: string;
  size: number;
  width: number;
  color?: string;
  weight?: 400 | 700 | 800;
  family?: 'Myeongjo' | 'Cinzel';
  align?: 'left' | 'center' | 'right';
  /** Outline drawn under the fill (stroke width in px). */
  stroke?: { color: string; width: number };
  letterSpacing?: number;
  lineHeight?: number;
  /** Words to set in bold black (rules-text keywords). */
  bold?: string[];
  boldColor?: string;
}

const ALIGN = { left: TextAlign.Left, center: TextAlign.Center, right: TextAlign.Right };

function build(spec: TextSpec, outline: boolean): SkParagraph | null {
  if (!FM) return null;
  const key = JSON.stringify(spec) + (outline ? '|o' : '');
  const hit = cache.get(key);
  if (hit) return hit;
  const family = spec.family ?? 'Myeongjo';
  const pb = Skia.ParagraphBuilder.Make({ textAlign: ALIGN[spec.align ?? 'center'] }, FM);
  const base = {
    fontFamilies: [family, 'Myeongjo'],
    fontSize: spec.size,
    fontStyle: { weight: spec.weight ?? 400 },
    letterSpacing: spec.letterSpacing,
    heightMultiplier: spec.lineHeight,
    fontVariations: family === 'Cinzel' ? [{ axis: 'wght', value: spec.weight ?? 700 }] : undefined,
    color: Skia.Color(spec.color ?? '#241608'),
  };
  let paint: ReturnType<typeof Skia.Paint> | undefined;
  if (outline && spec.stroke) {
    paint = Skia.Paint();
    paint.setStyle(PaintStyle.Stroke);
    paint.setStrokeWidth(spec.stroke.width);
    paint.setStrokeJoin(StrokeJoin.Round);
    paint.setColor(Skia.Color(spec.stroke.color));
  }
  const push = (extra: object = {}) => pb.pushStyle({ ...base, ...extra }, paint);
  if (spec.bold?.length) {
    const re = new RegExp(`(${spec.bold.map((k) => k.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')})`, 'g');
    for (const part of spec.text.split(re)) {
      if (!part) continue;
      const isKw = spec.bold.includes(part);
      push(isKw ? { fontStyle: { weight: 800 }, color: Skia.Color(spec.boldColor ?? '#000') } : {});
      pb.addText(part);
      pb.pop();
    }
  } else {
    push();
    pb.addText(spec.text);
    pb.pop();
  }
  const p = pb.build();
  p.layout(spec.width);
  cache.set(key, p);
  return p;
}

export function paragraph(spec: TextSpec) {
  return build(spec, false);
}

/** A paragraph whose box is `width` wide starting at x; y is the top, or the vertical centre if `centerY`. */
export const Txt = memo(function Txt({ x, y, centerY, ...spec }: TextSpec & { x: number; y: number; centerY?: boolean }) {
  const fill = build(spec, false);
  const line = spec.stroke ? build(spec, true) : null;
  if (!fill) return null;
  const top = centerY ? y - fill.getHeight() / 2 : y;
  return (
    <Group>
      {line && <Paragraph paragraph={line} x={x} y={top} width={spec.width} />}
      <Paragraph paragraph={fill} x={x} y={top} width={spec.width} />
    </Group>
  );
});

/** A stat number (cost, attack, health) centred on (cx, cy): white Cinzel with a black outline. */
export const Num = memo(function Num({ cx, cy, value, size, color = '#fff' }: { cx: number; cy: number; value: number | string; size: number; color?: string }) {
  const w = size * 3;
  return (
    <Txt x={cx - w / 2} y={cy} centerY text={String(value)} size={size} width={w} family="Cinzel" weight={700} color={color}
      stroke={{ color: '#000', width: size * 0.2 }} />
  );
});

/** Gold-leaf lettering (vertical metal gradient, dark outline and a cast shadow), centred in a box. */
export function goldParagraph(text: string, size: number, width: number, letterSpacing = 0, colors = ['#fff3c4', '#f0cd6a', '#c38f2c', '#8a5a20']) {
  if (!FM) return null;
  const key = `gold|${text}|${size}|${width}|${letterSpacing}|${colors.join()}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const paint = Skia.Paint();
  paint.setShader(Skia.Shader.MakeLinearGradient({ x: 0, y: 0 }, { x: 0, y: size * 1.15 }, colors.map((c) => Skia.Color(c)), null, 0));
  const pb = Skia.ParagraphBuilder.Make({ textAlign: TextAlign.Center }, FM);
  pb.pushStyle({ fontFamilies: ['Myeongjo'], fontSize: size, fontStyle: { weight: 800 }, letterSpacing, color: Skia.Color('#f0cd6a') }, paint);
  pb.addText(text);
  pb.pop();
  const p = pb.build();
  p.layout(width);
  cache.set(key, p);
  return p;
}
