// หิมะตก หนักเบาและทิศลมมาจากสมอง Rust เปลี่ยนเองไปเรื่อย ๆ
import { useFrame } from "@react-three/fiber";
import { useMemo, useRef } from "react";
import { AdditiveBlending, BufferAttribute, BufferGeometry, ShaderMaterial, Vector3 } from "three";
import { blow } from "../lib/sound";
import { weather } from "../wasm/slide";

const COUNT = 2600;
const BOX = 26;
const TALL = 13;

const vertex = `
  attribute float aPick;
  uniform vec3 uDrift;
  uniform float uSnow, uScale, uTime;
  varying float vFade;
  void main() {
    vec3 p = position + uDrift * vec3(1.0, 0.7 + aPick * 0.6, 1.0);
    p.x += sin(uTime * (0.6 + aPick) + aPick * 40.0) * 0.35;
    p.z += cos(uTime * (0.5 + aPick) + aPick * 70.0) * 0.25;
    p = mod(p + vec3(${BOX / 2}.0, 0.0, ${BOX / 2}.0), vec3(${BOX}.0, ${TALL}.0, ${BOX}.0)) - vec3(${BOX / 2}.0, 0.0, ${BOX / 2}.0);
    vec4 eye = modelViewMatrix * vec4(p, 1.0);
    float shown = step(fract(aPick * 7.13), uSnow);
    vFade = shown * smoothstep(0.0, 0.7, p.y) * (0.45 + 0.55 * aPick);
    gl_Position = projectionMatrix * eye;
    gl_PointSize = shown * min(uScale * (0.03 + 0.065 * aPick) / -eye.z, uScale * 0.0062);
  }`;
const fragment = `
  varying float vFade;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    gl_FragColor = vec4(1.0, 1.0, 1.0, smoothstep(0.5, 0.1, d) * vFade);
  }`;

export function Snowfall({ on }: { on: boolean }) {
  const seed = useMemo(() => crypto.getRandomValues(new Uint32Array(1))[0] ?? 1, []);
  const drift = useRef(new Vector3());
  const amount = useRef(0);
  const [geometry, material] = useMemo(() => {
    const at = new Float32Array(COUNT * 3);
    const pick = new Float32Array(COUNT);
    for (let i = 0; i < COUNT; i++) {
      at.set([(Math.random() - 0.5) * BOX, Math.random() * TALL, (Math.random() - 0.5) * BOX], i * 3);
      pick[i] = Math.random();
    }
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(at, 3));
    g.setAttribute("aPick", new BufferAttribute(pick, 1));
    const m = new ShaderMaterial({
      vertexShader: vertex,
      fragmentShader: fragment,
      uniforms: { uDrift: { value: drift.current }, uSnow: { value: 0 }, uScale: { value: 1 }, uTime: { value: 0 } },
      transparent: true,
      depthWrite: false,
      blending: AdditiveBlending,
    });
    return [g, m];
  }, []);

  useFrame(({ clock, size, gl }, dt) => {
    const [snow = 0, windX = 0, windZ = 0] = weather(seed, clock.elapsedTime + 14);
    amount.current += ((on ? snow : 0) - amount.current) * Math.min(1, dt * 1.5);
    blow(amount.current);
    const step = Math.min(dt, 0.05);
    drift.current.x += windX * step;
    drift.current.z += windZ * step;
    drift.current.y -= (0.9 + snow * 1.1) * step;
    const u = material.uniforms as Record<string, { value: number }>;
    if (u.uSnow) u.uSnow.value = amount.current;
    if (u.uTime) u.uTime.value = clock.elapsedTime;
    if (u.uScale) u.uScale.value = size.height * gl.getPixelRatio() * 1.75;
  });

  return <points geometry={geometry} material={material} frustumCulled={false} layers={1} />;
}
