// รอยไถลบนน้ำแข็ง ลูกศรใบ้ และวงจุดเริ่ม
import { useFrame } from "@react-three/fiber";
import { useMemo, useRef } from "react";
import { type Group, Shape } from "three";
import { between, spot } from "../lib/board";
import type { View } from "../lib/useGame";

function Groove({ from, to, side, age }: { from: number; to: number; side: number; age: number }) {
  const [ax, az] = spot(from, side);
  const [bx, bz] = spot(to, side);
  const long = Math.abs(bx - ax) + Math.abs(bz - az) + 0.1;
  const across = az === bz;
  return (
    <group position={[(ax + bx) / 2, 0.005 + age * 0.0002, (az + bz) / 2]} rotation-y={across ? 0 : Math.PI / 2}>
      {[-0.085, 0.085].map((off) => (
        <mesh key={off} rotation-x={-Math.PI / 2} position-z={off}>
          <planeGeometry args={[long, 0.055]} />
          <meshBasicMaterial color="#ffffff" transparent opacity={0.75 * age + 0.12} depthWrite={false} />
        </mesh>
      ))}
    </group>
  );
}

const chevron = (() => {
  const s = new Shape();
  s.moveTo(-0.2, -0.17);
  s.lineTo(0, 0.05);
  s.lineTo(0.2, -0.17);
  s.lineTo(0.2, 0.02);
  s.lineTo(0, 0.24);
  s.lineTo(-0.2, 0.02);
  s.closePath();
  return s;
})();

function Tip({ from, to, dir, side }: { from: number; to: number; dir: number; side: number }) {
  const all = useRef<Group>(null);
  const cells = useMemo(() => between(from, to, side), [from, to, side]);
  useFrame(({ clock }) => {
    all.current?.children.forEach((c, i) => {
      const k = (clock.elapsedTime * 2.2 - i * 0.28) % 1.6;
      const on = Math.max(0, 1 - Math.abs(((k + 1.6) % 1.6) - 0.5) * 1.5);
      c.scale.setScalar(0.85 + on * 0.4);
      c.position.y = 0.03 + on * 0.1;
    });
  });
  return (
    <group ref={all}>
      {cells.map((cell) => {
        const [x, z] = spot(cell, side);
        return (
          <mesh key={cell} position={[x, 0.03, z]} rotation={[-Math.PI / 2, 0, -dir * (Math.PI / 2)]}>
            <shapeGeometry args={[chevron]} />
            <meshBasicMaterial color="#ff6a1f" transparent opacity={0.95} depthWrite={false} />
          </mesh>
        );
      })}
    </group>
  );
}

export function Marks({ view }: { view: View }) {
  const [sx, sz] = spot(view.start, view.side);
  return (
    <>
      <mesh rotation-x={-Math.PI / 2} position={[sx, 0.004, sz]}>
        <ringGeometry args={[0.4, 0.44, 40]} />
        <meshBasicMaterial color="#17415c" transparent opacity={0.45} depthWrite={false} />
      </mesh>
      {view.trail.map(([from, to], i) => (
        <Groove key={`${i}-${from}-${to}`} from={from} to={to} side={view.side} age={(i + 1) / view.trail.length} />
      ))}
      {view.tip && <Tip from={view.at} to={view.tip.to} dir={view.tip.dir} side={view.side} />}
    </>
  );
}
