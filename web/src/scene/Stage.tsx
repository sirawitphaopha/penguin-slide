// ฉากทั้งหมด แสง กล้อง และของทุกชิ้น
import { Environment, Lightformer, Sparkles } from "@react-three/drei";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { useEffect, useRef } from "react";
import { type DirectionalLight, NeutralToneMapping, type PerspectiveCamera, SRGBColorSpace } from "three";
import type { GameApi } from "../lib/useGame";
import { Bursts, type Emit } from "./Bursts";
import { Field } from "./Field";
import { type Free, fitCamera } from "./fitCamera";
import { Goal } from "./Goal";
import { Marks } from "./Marks";
import { glint } from "./materials";
import type { Models } from "./models";
import { Penguin } from "./Penguin";
import { Snowfall } from "./Snowfall";

/** จอสัมผัสขนาดเล็กใช้น้ำแข็งแบบเบา ไม่วาดฉากซ้ำเพื่อทำเงาสะท้อน */
const fine = matchMedia("(pointer: fine)").matches;

function Eye({ side, free }: { side: number; free: Free }) {
  const { camera, size } = useThree();
  const shown = useRef(side);
  const last = useRef("");
  // ชั้นที่ 1 คือของที่ไม่ต้องสะท้อนบนน้ำแข็ง เช่นเกล็ดหิมะ
  useEffect(() => camera.layers.enable(1), [camera]);
  useFrame((_, dt) => {
    glint.value += dt;
    shown.current += (side - shown.current) * (1 - Math.exp(-7 * dt));
    if (Math.abs(side - shown.current) < 0.002) shown.current = side;
    const key = [shown.current, size.width, size.height, free.left, free.top, free.right, free.bottom].join();
    if (key === last.current) return;
    last.current = key;
    fitCamera(camera as PerspectiveCamera, shown.current, size.width, size.height, free);
  });
  return null;
}

function Sun({ side }: { side: number }) {
  const light = useRef<DirectionalLight>(null);
  useEffect(() => {
    const cam = light.current?.shadow.camera;
    if (!cam) return;
    const r = side * 0.78;
    Object.assign(cam, { left: -r, right: r, top: r, bottom: -r, near: 1, far: 50 });
    cam.updateProjectionMatrix();
  }, [side]);
  return (
    <directionalLight
      ref={light}
      position={[-9, 14, -5]}
      intensity={2.4}
      color="#ffdfb0"
      castShadow
      shadow-mapSize={[2048, 2048]}
      shadow-bias={-0.0004}
      shadow-normalBias={0.03}
      shadow-radius={5}
    />
  );
}

type Props = { game: GameApi; models: Models; free: Free; snowing: boolean; asleep: boolean };

export function Stage({ game, models, free, snowing, asleep }: Props) {
  const emit = useRef<Emit | null>(null);
  const view = game.view;
  if (!view) return null;
  return (
    <Canvas
      className="!absolute inset-0"
      shadows="percentage"
      dpr={[1, 2]}
      frameloop={asleep ? "never" : "always"}
      camera={{ fov: 30, near: 0.5, far: 140, position: [0, 14, 9] }}
      gl={{
        antialias: true,
        outputColorSpace: SRGBColorSpace,
        toneMapping: NeutralToneMapping,
        toneMappingExposure: 0.9,
      }}
    >
      <color attach="background" args={["#bfe0f0"]} />
      <fog attach="fog" args={["#bfe0f0", 24, 74]} />
      <Eye side={view.side} free={free} />
      <hemisphereLight args={["#c4e6ff", "#7fa9c6", 0.8]} />
      <Sun side={view.side} />
      <Environment resolution={128} frames={1}>
        <color attach="background" args={["#a9d6ea"]} />
        <Lightformer intensity={3} color="#fff1dc" position={[-6, 6, -4]} scale={[8, 4, 1]} />
        <Lightformer intensity={1.6} color="#e6f6ff" position={[5, 7, 5]} scale={[9, 5, 1]} />
        <Lightformer intensity={1.1} color="#ffd1b0" position={[0, 3, -9]} scale={[16, 2, 1]} />
      </Environment>
      <Field models={models} view={view} fine={fine} />
      <Marks view={view} />
      <Goal models={models} cell={view.goal} side={view.side} won={view.ending === "win"} />
      <Penguin key={view.map.code} models={models} view={view} game={game} emit={(...a) => emit.current?.(...a)} />
      <Bursts api={emit} />
      <Snowfall on={snowing} />
      <Sparkles
        count={view.side * 5}
        size={1.6}
        layers={1}
        speed={0.25}
        opacity={0.9}
        scale={[view.side, 0.5, view.side]}
        position-y={0.25}
        color="#ffffff"
      />
    </Canvas>
  );
}
