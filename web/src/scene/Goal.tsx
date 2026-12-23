// จุดหมาย เนินหิมะปักธงแดง ปลากระโดดอยู่ข้างบน
import { useFrame } from "@react-three/fiber";
import { useMemo, useRef } from "react";
import { DoubleSide, type Group, type Mesh, PlaneGeometry } from "three";
import { spot } from "../lib/board";
import { glass, scales, snow } from "./materials";
import type { Models } from "./models";

export function Goal({ models, cell, side, won }: { models: Models; cell: number; side: number; won: boolean }) {
  const fish = useRef<Group>(null);
  const ring = useRef<Mesh>(null);
  const cloth = useMemo(() => new PlaneGeometry(0.46, 0.27, 12, 4).translate(0.23, 0, 0), []);
  const [x, z] = spot(cell, side);

  useFrame(({ clock }) => {
    const t = clock.elapsedTime;
    const f = fish.current;
    if (f) {
      const hop = Math.abs(Math.sin(t * 2.3));
      f.position.y = won ? 1.62 + Math.sin(t * 5) * 0.06 : 0.27 + hop * 0.4;
      f.position.z = won ? 0.1 : 0.04;
      f.rotation.set(0.25 - hop * 0.6, 0.95 + Math.sin(t * 1.1) * 0.5, Math.sin(t * 11) * 0.16);
    }
    if (ring.current) {
      const s = 1 + ((t * 0.7) % 1) * 0.55;
      ring.current.scale.setScalar(s);
      (ring.current.material as unknown as { opacity: number }).opacity = 0.9 * (1.55 - s) * 1.8;
    }
    const at = cloth.attributes.position;
    if (at) {
      for (let i = 0; i < at.count; i++) {
        const px = at.getX(i);
        at.setZ(i, Math.sin(px * 13 - t * 6) * 0.055 * (px / 0.46));
      }
      at.needsUpdate = true;
      cloth.computeVertexNormals();
    }
  });

  return (
    <group position={[x, 0, z]}>
      <mesh geometry={models.mound} material={snow} castShadow receiveShadow />
      <mesh geometry={cloth} position={[-0.255, 1.02, -0.24]} castShadow>
        <meshStandardMaterial color="#ff4a2e" side={DoubleSide} roughness={0.75} />
      </mesh>
      <mesh ref={ring} rotation-x={-Math.PI / 2} position-y={0.012}>
        <ringGeometry args={[0.4, 0.455, 48]} />
        <meshBasicMaterial color="#ff7a00" transparent depthWrite={false} />
      </mesh>
      <group ref={fish}>
        <mesh geometry={models.fish} material={scales} castShadow />
        <mesh geometry={models.fishEyes} material={glass} />
      </group>
    </group>
  );
}
