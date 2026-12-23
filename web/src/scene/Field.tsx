// กระดาน น้ำแข็ง หิน หนาม หลุม และทุ่งหิมะรอบ ๆ
import { MeshReflectorMaterial } from "@react-three/drei";
import { useFrame } from "@react-three/fiber";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { type BufferGeometry, type InstancedMesh, type Material, Matrix4, Quaternion, Vector3 } from "three";
import { spot, TILE } from "../lib/board";
import { ask } from "../lib/brain";
import type { View } from "../lib/useGame";
import { iceTexture, waterTexture } from "./iceTexture";
import { shard, snow, stone } from "./materials";
import { type Models, toGeometry } from "./models";

const UP = new Vector3(0, 1, 0);
const water = waterTexture();
/** สุ่มแบบได้ค่าเดิมทุกครั้งจากเลขช่อง */
const pick = (n: number, k: number) => {
  const s = Math.sin(n * 127.1 + k * 311.7) * 43758.5453;
  return s - Math.floor(s);
};

type Item = { x: number; z: number; turn: number; size: number };

function Many({ shape, look, items, flat }: { shape: BufferGeometry; look: Material; items: Item[]; flat?: boolean }) {
  const ref = useRef<InstancedMesh>(null);
  useLayoutEffect(() => {
    const m = ref.current;
    if (!m) return;
    items.forEach((it, i) => {
      const q = new Quaternion().setFromAxisAngle(UP, it.turn);
      m.setMatrixAt(i, new Matrix4().compose(new Vector3(it.x, 0, it.z), q, new Vector3().setScalar(it.size)));
    });
    m.instanceMatrix.needsUpdate = true;
    m.computeBoundingSphere();
  }, [items]);
  if (!items.length) return null;
  return (
    <instancedMesh
      key={items.length}
      ref={ref}
      args={[shape, look, items.length]}
      castShadow={!flat}
      receiveShadow={!flat}
    />
  );
}

function useSpread(view: View, tile: number, kinds: number): Item[][] {
  return useMemo(() => {
    const groups: Item[][] = Array.from({ length: kinds }, () => []);
    view.tiles.forEach((t, cell) => {
      if (t !== tile) return;
      const [x, z] = spot(cell, view.side);
      const n = cell + view.goal * 169;
      groups[Math.floor(pick(n, 1) * kinds)]?.push({ x, z, turn: pick(n, 2) * 6.28, size: 0.94 + pick(n, 3) * 0.12 });
    });
    return groups;
  }, [view.tiles, view.side, view.goal, tile, kinds]);
}

function useForest(side: number): Item[][] {
  return useMemo(() => {
    const groups: Item[][] = [[], [], []];
    const half = side / 2;
    for (let i = 0; i < 170; i++) {
      const x = (pick(i, 11) - 0.5) * 46;
      const z = -pick(i, 12) * 26 + half * 0.6;
      const out = Math.max(Math.abs(x), -z) - half;
      // ข้างกระดานเว้นไว้ไม่ให้ต้นไม้บังแถวริม ด้านหลังเข้าใกล้ได้
      if (out < (Math.abs(x) > half ? 2.4 : 1.6)) continue;
      groups[i % 3]?.push({ x, z, turn: pick(i, 13) * 6.28, size: 0.6 + pick(i, 14) * 0.62 });
    }
    return groups;
  }, [side]);
}

function Snowfield({ side }: { side: number }) {
  const [shape, setShape] = useState<BufferGeometry | null>(null);
  useEffect(() => {
    let here = true;
    void ask<"ground">({ do: "ground", side }).then((m) => here && setShape(toGeometry(m)));
    return () => {
      here = false;
    };
  }, [side]);
  useEffect(() => () => shape?.dispose(), [shape]);
  return shape ? <mesh geometry={shape} material={snow} receiveShadow /> : null;
}

function Ice({ side, fine }: { side: number; fine: boolean }) {
  const map = useMemo(() => iceTexture(side), [side]);
  useEffect(() => () => map.dispose(), [map]);
  return (
    <mesh rotation-x={-Math.PI / 2} receiveShadow>
      <planeGeometry args={[side, side]} />
      {fine ? (
        <MeshReflectorMaterial
          map={map}
          resolution={768}
          mirror={0.42}
          mixBlur={0.9}
          mixStrength={1.15}
          blur={[220, 60]}
          roughness={0.32}
          metalness={0.05}
          depthScale={0.7}
          minDepthThreshold={0.4}
          maxDepthThreshold={1.3}
        />
      ) : (
        <meshPhysicalMaterial map={map} roughness={0.16} clearcoat={1} clearcoatRoughness={0.12} />
      )}
    </mesh>
  );
}

function Holes({ models, view }: { models: Models; view: View }) {
  const cells = useMemo(() => [...view.tiles.keys()].filter((c) => view.tiles[c] === TILE.hole), [view.tiles]);
  const rings = useRef<(InstancedMesh | { scale: Vector3; material: { opacity: number } } | null)[]>([]);
  useFrame(({ clock }) => {
    rings.current.forEach((r, i) => {
      if (!r) return;
      const k = (clock.elapsedTime * 0.35 + i * 0.37) % 1;
      r.scale.setScalar(0.25 + k * 0.75);
      (r.material as { opacity: number }).opacity = (1 - k) * 0.55;
    });
  });
  return cells.map((cell, i) => {
    const [x, z] = spot(cell, view.side);
    const rim = models.rim[i % models.rim.length];
    return (
      <group key={cell} position={[x, 0, z]}>
        <mesh rotation-x={-Math.PI / 2} position-y={0.006}>
          <circleGeometry args={[0.43, 40]} />
          <meshPhysicalMaterial map={water} roughness={0.06} clearcoat={1} />
        </mesh>
        <mesh
          ref={(m) => {
            rings.current[i] = m as unknown as InstancedMesh;
          }}
          rotation-x={-Math.PI / 2}
          position-y={0.012}
        >
          <ringGeometry args={[0.34, 0.37, 40]} />
          <meshBasicMaterial color="#c9f1fb" transparent depthWrite={false} />
        </mesh>
        <mesh geometry={rim} material={shard} rotation-y={i * 1.7} castShadow receiveShadow />
      </group>
    );
  });
}

export function Field({ models, view, fine }: { models: Models; view: View; fine: boolean }) {
  const rocks = useSpread(view, TILE.rock, models.rock.length);
  const spikes = useSpread(view, TILE.spikes, models.spikes.length);
  const forest = useForest(view.side);
  return (
    <>
      <Ice side={view.side} fine={fine} />
      <Snowfield side={view.side} />
      {models.rock.map((g, i) => (
        <Many key={g.uuid} shape={g} look={stone} items={rocks[i] ?? []} />
      ))}
      {models.spikes.map((g, i) => (
        <Many key={g.uuid} shape={g} look={shard} items={spikes[i] ?? []} />
      ))}
      {models.pine.map((g, i) => (
        <Many key={g.uuid} shape={g} look={stone} items={forest[i] ?? []} flat />
      ))}
      <Holes models={models} view={view} />
    </>
  );
}
