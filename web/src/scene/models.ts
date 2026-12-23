// โมเดลที่ปั้นจาก Rust แปลงเป็นชิ้นที่ three.js วาดได้ ปั้นครั้งเดียวใช้ทั้งเกม
import { useEffect, useState } from "react";
import { BufferAttribute, BufferGeometry } from "three";
import { ask, type MeshData } from "../lib/brain";

const ONE = ["body", "wing", "foot", "eyes", "scarf", "fish", "fishEyes"] as const;
const MANY = { rock: [7, 6], pine: [8, 3], spikes: [9, 3], rim: [10, 3] } as const;
const MOUND = 11;

export type Models = Record<(typeof ONE)[number] | "mound", BufferGeometry> &
  Record<keyof typeof MANY, BufferGeometry[]>;

export function toGeometry(mesh: MeshData): BufferGeometry {
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(mesh.positions, 3));
  g.setAttribute("normal", new BufferAttribute(mesh.normals, 3));
  g.setAttribute("color", new BufferAttribute(mesh.colors, 3));
  g.setIndex(new BufferAttribute(mesh.indices, 1));
  return g;
}

const carve = async (part: number, variant = 0) => toGeometry(await ask<"sculpt">({ do: "sculpt", part, variant }));

async function carveAll(): Promise<Models> {
  const groups = Object.entries(MANY).map(async ([name, [part, count]]) => {
    return [name, await Promise.all(Array.from({ length: count }, (_, v) => carve(part, v)))] as const;
  });
  const singles = [
    ...ONE.map(async (name, i) => [name, await carve(i)] as const),
    carve(MOUND).then((g) => ["mound", g] as const),
  ];
  return Object.fromEntries(await Promise.all([...singles, ...groups])) as Models;
}

let once: Promise<Models> | null = null;

/** `null` ระหว่างกำลังปั้น */
export function useModels(): Models | null {
  const [models, setModels] = useState<Models | null>(null);
  useEffect(() => {
    let here = true;
    once ??= carveAll();
    void once.then((m) => here && setModels(m));
    return () => {
      here = false;
    };
  }, []);
  return models;
}
