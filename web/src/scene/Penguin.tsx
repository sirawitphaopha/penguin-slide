// เพนกวิน พุ่งนอนคว่ำตอนไถล ลุกยืนตอนหยุด ดีใจตอนได้ปลา จมตอนตกหลุม
import { useFrame } from "@react-three/fiber";
import { useMemo, useRef } from "react";
import { type Group, MathUtils } from "three";
import { spot } from "../lib/board";
import { play } from "../lib/sound";
import { type GameApi, spikesOn, type View } from "../lib/useGame";
import type { Emit } from "./Bursts";
import { Idler } from "./idle";
import { feather, glass, NECK, neck, skin, torso, wool } from "./materials";
import type { Models } from "./models";

const HEADING = [Math.PI, Math.PI / 2, 0, -Math.PI / 2];
const RESTING = [0.45, 0.75, 0, -0.75];
const STEP: [number, number][] = [
  [0, -1],
  [1, 0],
  [0, 1],
  [-1, 0],
];
const { damp, clamp } = MathUtils;

/** หมุนเข้าหามุมเป้าหมายทางที่ใกล้กว่า */
function turn(now: number, want: number, dt: number) {
  const gap = Math.atan2(Math.sin(want - now), Math.cos(want - now));
  return now + gap * (1 - Math.exp(-14 * dt));
}

type Props = { models: Models; view: View; game: GameApi; emit: Emit };

export function Penguin({ models, view, game, emit }: Props) {
  const root = useRef<Group>(null);
  const lean = useRef<Group>(null);
  const left = useRef<Group>(null);
  const right = useRef<Group>(null);
  const eyes = useRef<Group>(null);
  const head = useRef<Group>(null);
  const footR = useRef<Group>(null);
  const footL = useRef<Group>(null);
  // ตัวละครถูกสร้างใหม่ทุกแมพ แมพใหม่จึงได้โบกมือทักใหม่
  const idler = useMemo(
    () =>
      new Idler((act) => {
        if (act === "wave" || act === "cheer") play("hello", { after: 0.25 });
        if (act === "gaze") play("hello", { after: 0.6, gain: 0.45 });
        if (act === "shake") play("ruffle");
      }),
    [],
  );
  const pose = useRef({
    prone: 0,
    yaw: 0,
    flap: 0.12,
    right: 0,
    left: 0,
    step: 0,
    seen: 0,
    stung: 0,
    endAt: 0,
    ending: view.ending,
    dust: 0,
  });

  useFrame(({ clock, camera }, rawDt) => {
    const g = root.current;
    const body = lean.current;
    if (!g || !body || !left.current || !right.current || !eyes.current || !head.current) return;
    const dt = Math.min(rawDt, 0.05);
    const p = pose.current;
    const m = game.motion.current;
    const now = performance.now();
    const time = clock.elapsedTime;
    const [ax, az] = spot(m.from, view.side);
    const [bx, bz] = spot(m.to, view.side);
    const [dx, dz] = STEP[m.dir] ?? [0, 1];
    let [x, z, y, roll, squash] = [bx, bz, 0, 0, 0];

    if (p.seen !== m.since) {
      p.seen = m.since;
      p.stung = 0;
    }
    if (m.kind === "slide") {
      const k = clamp((now - m.since) / m.ms, 0, 1);
      const e = 1 - (1 - k) ** 1.35;
      x = ax + (bx - ax) * e;
      z = az + (bz - az) * e;
      y = Math.sin(clamp(k * 5, 0, 1) * Math.PI) * 0.12;
      const gone = Math.abs(x - ax) + Math.abs(z - az);
      const spikes = spikesOn(view, m);
      const hit = spikes[p.stung];
      if (hit !== undefined) {
        const [hx, hz] = spot(hit, view.side);
        if (gone >= Math.abs(hx - ax) + Math.abs(hz - az) - 0.25) {
          p.stung++;
          emit("shard", hx, hz);
          game.sting();
        }
      }
      if (gone - p.dust > 0.4 || p.dust > gone) {
        p.dust = gone;
        emit("dust", x - dx * 0.4, z - dz * 0.4);
      }
      if (k >= 1) {
        emit("snow", bx + dx * 0.42, bz + dz * 0.42);
        game.land();
      }
    } else if (m.kind === "bump") {
      const k = clamp((now - m.since) / m.ms, 0, 1);
      const push = Math.sin(k * Math.PI) * 0.16;
      x += dx * push;
      z += dz * push;
      if (k >= 1) game.land();
    } else {
      squash = Math.max(0, 1 - (now - m.since) / 200) * (p.prone > 0.3 ? 0.16 : 0);
    }

    if (view.ending !== p.ending) {
      p.ending = view.ending;
      p.endAt = now;
      if (view.ending === "sunk") emit("water", bx, bz);
      if (view.ending === "win") emit("star", bx, bz);
    }
    const since = (now - p.endAt) / 1000;
    let prone = m.kind === "slide" ? 1 : 0;
    let yaw = m.kind === "slide" ? (HEADING[m.dir] ?? 0) : (RESTING[m.dir] ?? 0) + Math.sin(time * 0.6) * 0.12;
    let flap = 0.1 + Math.sin(time * 1.7) * 0.03;
    if (m.kind === "slide") flap = 1.0 + Math.sin(time * 26) * 0.08;
    const waiting = m.kind === "rest" && !view.ending;
    if (!waiting) idler.stop();
    const idle = waiting ? idler.pose(time) : null;
    // ทิศจากเพนกวินไปหาคนเล่น คือไปหากล้อง
    const toYou = Math.atan2(camera.position.x - x, camera.position.z - z);
    const up = Math.atan2(camera.position.y - 0.9, Math.hypot(camera.position.x - x, camera.position.z - z));
    if (idle) {
      yaw = yaw * (1 - idle.greet) + toYou * idle.greet + idle.yaw;
      y = idle.hop;
      roll = idle.sway;
    }
    if (view.ending === "win") {
      y = Math.abs(Math.sin(since * 6.2)) * 0.42 * Math.max(0.25, 1 - since * 0.28);
      yaw = since < 1.0 ? since * Math.PI * 2 : Math.sin(time * 1.4) * 0.25;
      flap = 1.25 + Math.sin(time * 24) * 0.55;
    } else if (view.ending === "sunk") {
      prone = 0;
      y = -Math.min(1.5, since * since * 3.2);
      flap = 1.7 + Math.sin(time * 30) * 0.4;
      yaw = since * 5;
    } else if (view.ending === "hurt") {
      prone = 0;
      roll = Math.min(1.5, since * 5);
      y = 0.16 * Math.min(1, since * 4);
      yaw = 0;
    }

    p.prone = damp(p.prone, prone, 17, dt);
    p.yaw = turn(p.yaw, yaw, dt);
    p.flap = damp(p.flap, flap, 16, dt);
    g.position.set(x, y, z);
    g.visible = y > -1.35;
    const breath = Math.sin(time * 2.2) * 0.008 * (1 - p.prone);
    g.scale.set(1 + squash * 0.5 - breath, 1 - squash + breath, 1 + squash * 0.5 - breath);
    // เอนไปทางหลังจอนิดหนึ่งเสมอ ไม่ว่าหันทางไหน กล้องมองลงมาจึงเห็นตัวตั้งตรง
    const upright = 1 - p.prone;
    g.rotation.set(-0.2 * upright, p.yaw, roll);
    body.rotation.x = p.prone * (Math.PI / 2 - 0.1);
    body.position.set(0, p.prone * 0.225, -0.42 * p.prone);
    p.right = damp(p.right, idle?.right ?? 0, 18, dt);
    p.left = damp(p.left, idle?.left ?? 0, 18, dt);
    right.current.rotation.set(p.prone * 0.35, 0, p.flap + p.right);
    left.current.rotation.set(p.prone * 0.35, 0, -p.flap - p.left);
    const gaze = idle?.gaze ?? (view.ending === "win" ? 0.8 : 0);
    const aside = Math.atan2(Math.sin(toYou - p.yaw), Math.cos(toYou - p.yaw));
    neck.twist.value = damp(neck.twist.value, (idle?.twist ?? 0) + clamp(aside, -0.85, 0.85) * gaze, 11, dt);
    // ตัวเอนอยู่แล้ว 0.2 หัวเงยเพิ่มแค่ส่วนที่เหลือ และไม่เกินที่คอเพนกวินทำได้
    neck.nod.value = damp(neck.nod.value, -clamp(up - 0.2, 0, 0.82) * gaze, 11, dt);
    neck.tilt.value = damp(neck.tilt.value, idle?.tilt ?? 0, 16, dt);
    head.current.rotation.set(neck.nod.value, neck.twist.value, neck.tilt.value, "YXZ");
    const step = idle?.step ?? 0;
    // เท้าแตะพื้นตอนสลับข้าง
    if (step * p.step < 0) play("patter");
    if (step) p.step = step;
    if (footR.current) footR.current.position.y = Math.max(0, step) * 0.075;
    if (footL.current) footL.current.position.y = Math.max(0, -step) * 0.075;
    const shut = view.ending === "hurt" || time % 3.7 < 0.12;
    eyes.current.scale.y = damp(eyes.current.scale.y, shut ? 0.12 : 1, 40, dt);
  });

  return (
    <group ref={root}>
      <group ref={lean} scale={1.1}>
        <mesh geometry={models.body} material={torso} castShadow receiveShadow />
        <mesh geometry={models.scarf} material={wool} castShadow receiveShadow />
        <group ref={head} position-y={NECK}>
          <group ref={eyes} position-y={0.826 - NECK}>
            <mesh geometry={models.eyes} material={glass} position-y={-0.826} />
          </group>
        </group>
        <group ref={right} position={[0.188, 0.565, 0]}>
          <mesh geometry={models.wing} material={feather} castShadow />
        </group>
        <group ref={left} position={[-0.188, 0.565, 0]}>
          <mesh geometry={models.wing} material={feather} scale-x={-1} castShadow />
        </group>
        <group ref={footR}>
          <mesh geometry={models.foot} material={skin} position={[0.095, 0.034, 0.05]} rotation-y={0.22} castShadow />
        </group>
        <group ref={footL}>
          <mesh geometry={models.foot} material={skin} position={[-0.095, 0.034, 0.05]} rotation-y={-0.22} castShadow />
        </group>
      </group>
    </group>
  );
}
