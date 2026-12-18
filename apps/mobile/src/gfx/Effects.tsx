// Short-lived effects: floating numbers, spark bursts, projectiles, area flashes. Each removes itself via onDone.
import { useEffect } from 'react';
import { BlurMask, Circle, Group, Rect, RadialGradient, vec } from '@shopify/react-native-skia';
import { Easing, useDerivedValue, useSharedValue, withTiming } from 'react-native-reanimated';
import { scheduleOnRN } from 'react-native-worklets';
import { Txt } from './text';

export type Fx =
  | { id: number; k: 'float'; x: number; y: number; text: string; color: string }
  | { id: number; k: 'burst'; x: number; y: number; color: string; n?: number }
  | { id: number; k: 'bolt'; x: number; y: number; tx: number; ty: number; color: string }
  | { id: number; k: 'flash'; color: string; W: number };

function useProgress(ms: number, onDone: () => void, easing = Easing.out(Easing.cubic)) {
  const t = useSharedValue(0);
  useEffect(() => {
    t.value = withTiming(1, { duration: ms, easing }, (fin) => { if (fin) scheduleOnRN(onDone); });
  }, []);
  return t;
}

function Float({ fx, onDone }: { fx: Extract<Fx, { k: 'float' }>; onDone: () => void }) {
  const t = useProgress(1000, onDone);
  const tr = useDerivedValue(() => [{ translateY: -38 * t.value }, { scale: t.value < 0.15 ? 0.6 + t.value * 4 : 1.2 - t.value * 0.2 }]);
  const op = useDerivedValue(() => (t.value < 0.7 ? 1 : 1 - (t.value - 0.7) / 0.3));
  return (
    <Group transform={[{ translateX: fx.x }, { translateY: fx.y }]}>
      <Group transform={tr} opacity={op}>
        <Txt x={-50} y={0} centerY text={fx.text} size={26} width={100} family="Cinzel" weight={700} color={fx.color}
          stroke={{ color: '#000', width: 5 }} />
      </Group>
    </Group>
  );
}

function Spark({ t, a, d, x, y, color }: { t: { value: number }; a: number; d: number; x: number; y: number; color: string }) {
  const cx = useDerivedValue(() => x + Math.cos(a) * d * t.value);
  const cy = useDerivedValue(() => y + Math.sin(a) * d * t.value + 18 * t.value * t.value);
  const r = useDerivedValue(() => 3.2 * (1 - t.value) + 0.4);
  const op = useDerivedValue(() => 1 - t.value);
  return <Circle cx={cx} cy={cy} r={r} color={color} opacity={op}><BlurMask blur={1.5} style="solid" /></Circle>;
}
function Burst({ fx, onDone }: { fx: Extract<Fx, { k: 'burst' }>; onDone: () => void }) {
  const t = useProgress(620, onDone);
  const n = fx.n ?? 14;
  const parts = Array.from({ length: n }, (_, i) => ({ a: (Math.PI * 2 * i) / n + (i % 3) * 0.3, d: 26 + ((i * 37) % 22) }));
  const ring = useDerivedValue(() => 6 + 34 * t.value);
  const ringOp = useDerivedValue(() => 0.8 * (1 - t.value));
  return (
    <Group>
      <Circle cx={fx.x} cy={fx.y} r={ring} color={fx.color} style="stroke" strokeWidth={3} opacity={ringOp}><BlurMask blur={4} style="solid" /></Circle>
      {parts.map((p, i) => <Spark key={i} t={t} a={p.a} d={p.d} x={fx.x} y={fx.y} color={fx.color} />)}
    </Group>
  );
}

function Bolt({ fx, onDone }: { fx: Extract<Fx, { k: 'bolt' }>; onDone: () => void }) {
  const t = useProgress(300, onDone, Easing.in(Easing.quad));
  const cx = useDerivedValue(() => fx.x + (fx.tx - fx.x) * t.value);
  const cy = useDerivedValue(() => fx.y + (fx.ty - fx.y) * t.value - Math.sin(t.value * Math.PI) * 40);
  return (
    <Group>
      <Circle cx={cx} cy={cy} r={11} color={fx.color} opacity={0.55}><BlurMask blur={10} style="normal" /></Circle>
      <Circle cx={cx} cy={cy} r={4.5} color="#fff8e0" />
    </Group>
  );
}

function Flash({ fx, onDone }: { fx: Extract<Fx, { k: 'flash' }>; onDone: () => void }) {
  const t = useProgress(520, onDone);
  const op = useDerivedValue(() => Math.sin(t.value * Math.PI) * 0.4);
  return (
    <Rect x={0} y={0} width={fx.W} height={400} opacity={op}>
      <RadialGradient c={vec(fx.W / 2, 200)} r={fx.W * 0.6} colors={[fx.color, 'transparent']} />
    </Rect>
  );
}

export function EffectLayer({ items, remove }: { items: Fx[]; remove: (id: number) => void }) {
  return (
    <Group>
      {items.map((fx) => {
        const done = () => remove(fx.id);
        switch (fx.k) {
          case 'float': return <Float key={fx.id} fx={fx} onDone={done} />;
          case 'burst': return <Burst key={fx.id} fx={fx} onDone={done} />;
          case 'bolt': return <Bolt key={fx.id} fx={fx} onDone={done} />;
          case 'flash': return <Flash key={fx.id} fx={fx} onDone={done} />;
        }
      })}
    </Group>
  );
}
