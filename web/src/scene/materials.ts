// วัสดุที่ใช้ร่วมกันทั้งฉาก สีมาจากจุดของโมเดล
import { Color, MeshPhysicalMaterial, MeshStandardMaterial, type WebGLProgramParametersWithUniforms } from "three";

/** เวลาที่ใช้ร่วมกันของเกล็ดวิบวับ */
export const glint = { value: 0 };

export const feather = new MeshPhysicalMaterial({
  vertexColors: true,
  roughness: 0.58,
  sheen: 0.55,
  sheenRoughness: 0.45,
  sheenColor: new Color("#cfe6ff"),
});
/** หัวเพนกวิน หันกับเอียงได้โดยไม่ต้องแยกชิ้น บิดเฉพาะช่วงคอ รอยต่อจึงไม่ขาด */
export const neck = { twist: { value: 0 }, nod: { value: 0 }, tilt: { value: 0 } };
/** ความสูงของคอ จุดหมุนของหัว */
export const NECK = 0.66;

function bend(shader: WebGLProgramParametersWithUniforms) {
  shader.uniforms.uTwist = neck.twist;
  shader.uniforms.uNod = neck.nod;
  shader.uniforms.uTilt = neck.tilt;
  shader.vertexShader = shader.vertexShader
    .replace(
      "#include <common>",
      `#include <common>
      uniform float uTwist, uNod, uTilt;
      mat3 headTurn(float y) {
        float w = smoothstep(0.54, 0.75, y);
        float a = uTwist * w, b = uTilt * w, d = uNod * w;
        float s = sin(a), c = cos(a), u = sin(b), v = cos(b), p = sin(d), q = cos(d);
        return mat3(c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c)
          * mat3(1.0, 0.0, 0.0, 0.0, q, p, 0.0, -p, q) * mat3(v, u, 0.0, -u, v, 0.0, 0.0, 0.0, 1.0);
      }`,
    )
    .replace(
      "#include <beginnormal_vertex>",
      "#include <beginnormal_vertex>\nobjectNormal = headTurn(position.y) * objectNormal;",
    )
    .replace(
      "#include <begin_vertex>",
      `#include <begin_vertex>
      transformed = headTurn(position.y) * (transformed - vec3(0.0, ${NECK}, 0.0)) + vec3(0.0, ${NECK}, 0.0);`,
    );
}
/** ขนลำตัวกับผ้าพันคอ ใช้เฉพาะชิ้นที่ต้องบิดตามคอ ครีบใช้ `feather` ธรรมดา */
export const torso = feather.clone();
torso.onBeforeCompile = bend;
export const skin = new MeshPhysicalMaterial({
  vertexColors: true,
  roughness: 0.42,
  clearcoat: 0.35,
  clearcoatRoughness: 0.4,
});
export const wool = new MeshStandardMaterial({ vertexColors: true, roughness: 0.95 });
wool.onBeforeCompile = bend;
export const glass = new MeshPhysicalMaterial({ vertexColors: true, roughness: 0.04, clearcoat: 1 });
export const scales = new MeshPhysicalMaterial({
  vertexColors: true,
  roughness: 0.26,
  clearcoat: 0.9,
  clearcoatRoughness: 0.2,
  iridescence: 0.35,
});
export const stone = new MeshStandardMaterial({ vertexColors: true, roughness: 0.86 });
export const shard = new MeshPhysicalMaterial({
  vertexColors: true,
  roughness: 0.1,
  clearcoat: 1,
  emissive: new Color("#7fd6f2"),
  emissiveIntensity: 0.05,
  flatShading: true,
});
export const snow = new MeshStandardMaterial({ vertexColors: true, roughness: 0.92 });

/** หิมะมีเกล็ดสะท้อนแสงวูบวาบสลับจุดกันไป */
function sparkle(shader: WebGLProgramParametersWithUniforms) {
  shader.uniforms.uGlint = glint;
  shader.vertexShader = shader.vertexShader
    .replace("#include <common>", "#include <common>\nvarying vec3 vSpot;")
    .replace(
      "#include <begin_vertex>",
      `#include <begin_vertex>
      vec4 spotAt = vec4(position, 1.0);
      #ifdef USE_INSTANCING
        spotAt = instanceMatrix * spotAt;
      #endif
      vSpot = (modelMatrix * spotAt).xyz;`,
    );
  shader.fragmentShader = shader.fragmentShader
    .replace(
      "#include <common>",
      `#include <common>
      uniform float uGlint;
      varying vec3 vSpot;
      float grainOf(vec3 p) { return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }`,
    )
    .replace(
      "#include <opaque_fragment>",
      `vec3 cellAt = floor(vSpot * 30.0);
      float pick = grainOf(cellAt);
      vec3 inside = fract(vSpot * 30.0) - 0.5;
      float dotShape = smoothstep(0.42, 0.05, length(inside));
      float blink = pow(max(0.0, sin(uGlint * (0.7 + pick * 1.9) + pick * 611.0)), 26.0);
      float far = 1.0 - smoothstep(9.0, 26.0, length(vSpot.xz));
      float bright = step(0.955, pick) * blink * dotShape * far * step(0.55, diffuseColor.b);
      outgoingLight += vec3(1.0, 0.97, 0.9) * bright * 1.6;
      #include <opaque_fragment>`,
    );
}
snow.onBeforeCompile = sparkle;
stone.onBeforeCompile = sparkle;
