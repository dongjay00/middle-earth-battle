// A sprite holder that glides to wherever the layout puts it. Event playback can also make it lunge, shake,
// pop or fade through the registry (keyed by 'u<uid>', 'h<player>', 'c<uid>').
import { useEffect } from 'react';
import { Group } from '@shopify/react-native-skia';
import {
  Easing, useDerivedValue, useSharedValue, withSequence, withSpring, withTiming,
} from 'react-native-reanimated';

export interface MoverHandle {
  x: number; y: number;
  lunge: (tx: number, ty: number) => void;
  shake: () => void;
  pop: () => void;
  fade: () => void;
}
export const registry = new Map<string, MoverHandle>();

const EASE = Easing.bezier(0.2, 0.8, 0.3, 1);

export function Mover({ id, x, y, s = 1, r = 0, o = 1, from, dur = 340, children }: {
  id?: string; x: number; y: number; s?: number; r?: number; o?: number;
  /** Where it appears from on first mount. */
  from?: { x: number; y: number; s?: number; r?: number; o?: number };
  dur?: number; children: React.ReactNode;
}) {
  const X = useSharedValue(from?.x ?? x);
  const Y = useSharedValue(from?.y ?? y);
  const SC = useSharedValue(from?.s ?? s);
  const R = useSharedValue(from?.r ?? r);
  const O = useSharedValue(from?.o ?? o);
  const LX = useSharedValue(0);
  const LY = useSharedValue(0);
  const POP = useSharedValue(1);

  useEffect(() => {
    const cfg = { duration: dur, easing: EASE };
    X.value = withTiming(x, cfg);
    Y.value = withTiming(y, cfg);
    SC.value = withTiming(s, cfg);
    R.value = withTiming(r, cfg);
    O.value = withTiming(o, { duration: dur * 0.6 });
  }, [x, y, s, r, o, dur]);

  useEffect(() => {
    if (!id) return;
    registry.set(id, {
      x, y,
      lunge: (tx, ty) => {
        const dx = (tx - x) * 0.82, dy = (ty - y) * 0.82;
        LX.value = withSequence(withTiming(-dx * 0.08, { duration: 120 }), withTiming(dx, { duration: 150, easing: Easing.in(Easing.quad) }), withTiming(0, { duration: 260, easing: EASE }));
        LY.value = withSequence(withTiming(-dy * 0.08, { duration: 120 }), withTiming(dy, { duration: 150, easing: Easing.in(Easing.quad) }), withTiming(0, { duration: 260, easing: EASE }));
      },
      shake: () => {
        LX.value = withSequence(withTiming(-5, { duration: 40 }), withTiming(5, { duration: 60 }), withTiming(-3, { duration: 60 }), withTiming(0, { duration: 60 }));
      },
      pop: () => {
        POP.value = withSequence(withTiming(1.18, { duration: 120 }), withSpring(1, { damping: 9, stiffness: 180 }));
      },
      fade: () => {
        O.value = withTiming(0, { duration: 320 });
        POP.value = withTiming(0.7, { duration: 320 });
      },
    });
    return () => { registry.delete(id); };
  }, [id, x, y]);

  const transform = useDerivedValue(() => [
    { translateX: X.value + LX.value },
    { translateY: Y.value + LY.value },
    { rotate: (R.value * Math.PI) / 180 },
    { scale: SC.value * POP.value },
  ]);
  return <Group transform={transform} opacity={O}>{children}</Group>;
}
