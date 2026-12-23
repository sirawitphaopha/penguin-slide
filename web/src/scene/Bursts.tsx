// เศษที่กระเด็น หิมะ หนามแตก น้ำ ดาว ใช้ก้อนชุดเดียววนใช้ซ้ำ
import { useFrame } from "@react-three/fiber";
import { type RefObject, useImperativeHandle, useMemo, useRef } from "react";
import { Color, type InstancedMesh, Object3D } from "three";

export type Kind = "dust" | "snow" | "shard" | "water" | "star";
export type Emit = (kind: Kind, x: number, z: number) => void;

const MAX = 260;
const LOOK: Record<Kind, { n: number; up: number; out: number; size: number; life: number; colors: string[] }> = {
  dust: { n: 3, up: 0.7, out: 0.7, size: 0.05, life: 0.45, colors: ["#ffffff", "#e2f4fb"] },
  snow: { n: 18, up: 2.3, out: 1.7, size: 0.075, life: 0.7, colors: ["#ffffff", "#dff3fb"] },
  shard: { n: 22, up: 3.0, out: 2.0, size: 0.085, life: 0.8, colors: ["#ff4b55", "#bdeafa", "#ffffff"] },
  water: { n: 46, up: 4.6, out: 1.7, size: 0.085, life: 1.0, colors: ["#1f86a8", "#8ed8ea", "#ffffff"] },
  star: { n: 60, up: 5.0, out: 2.6, size: 0.095, life: 1.5, colors: ["#ffd23f", "#ff7a3d", "#ffffff", "#5fd0ea"] },
};
const calm = matchMedia("(prefers-reduced-motion: reduce)");

type Bit = {
  x: number;
  y: number;
  z: number;
  u: number;
  v: number;
  w: number;
  age: number;
  life: number;
  size: number;
};

export function Bursts({ api }: { api: RefObject<Emit | null> }) {
  const mesh = useRef<InstancedMesh>(null);
  const next = useRef(0);
  const settled = useRef(false);
  const dummy = useMemo(() => new Object3D(), []);
  const bits = useMemo<Bit[]>(
    () => Array.from({ length: MAX }, () => ({ x: 0, y: 0, z: 0, u: 0, v: 0, w: 0, age: 9, life: 1, size: 0 })),
    [],
  );

  useImperativeHandle(
    api,
    () => (kind, x, z) => {
      if (calm.matches) return;
      const look = LOOK[kind];
      const tint = new Color();
      for (let i = 0; i < look.n; i++) {
        const at = next.current++ % MAX;
        const bit = bits[at];
        if (!bit) continue;
        const a = Math.random() * Math.PI * 2;
        const out = look.out * (0.3 + Math.random() * 0.7);
        Object.assign(bit, {
          x: x + Math.cos(a) * 0.12,
          y: 0.08,
          z: z + Math.sin(a) * 0.12,
          u: Math.cos(a) * out,
          v: look.up * (0.45 + Math.random() * 0.55),
          w: Math.sin(a) * out,
          age: 0,
          life: look.life * (0.6 + Math.random() * 0.4),
          size: look.size * (0.6 + Math.random() * 0.8),
        });
        mesh.current?.setColorAt(at, tint.set(look.colors[i % look.colors.length] ?? "#ffffff"));
      }
      if (mesh.current?.instanceColor) mesh.current.instanceColor.needsUpdate = true;
    },
    [bits],
  );

  useFrame((_, dt) => {
    const m = mesh.current;
    // ไม่มีเศษลอยอยู่ก็ไม่ต้องคำนวณ
    if (!m || (settled.current && bits.every((b) => b.age > b.life))) return;
    settled.current = bits.every((b) => b.age + dt > b.life);
    bits.forEach((b, i) => {
      b.age += dt;
      const left = 1 - b.age / b.life;
      if (left > 0) {
        b.v -= 9.5 * dt;
        b.x += b.u * dt;
        b.y = Math.max(0.02, b.y + b.v * dt);
        b.z += b.w * dt;
      }
      dummy.position.set(b.x, b.y, b.z);
      dummy.rotation.set(b.age * 7 + i, b.age * 9, i);
      dummy.scale.setScalar(left > 0 ? b.size * Math.min(1, left * 2.2) : 0);
      dummy.updateMatrix();
      m.setMatrixAt(i, dummy.matrix);
    });
    m.instanceMatrix.needsUpdate = true;
  });

  return (
    <instancedMesh ref={mesh} args={[undefined, undefined, MAX]} frustumCulled={false}>
      <icosahedronGeometry args={[1, 0]} />
      <meshStandardMaterial roughness={0.25} flatShading />
    </instancedMesh>
  );
}
