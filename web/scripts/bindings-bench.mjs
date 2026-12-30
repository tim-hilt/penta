// The web backend of the bindings generator against `wasm-bindgen`, on the same
// functions in one wasm module (`scripts/web-bindings-bench.sh`). Prints how long
// each takes with each, best of several runs, and exits 1 if ours is more than 10 %
// slower on any.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const dir = process.argv[2];
const generated = await import(pathToFileURL(`${process.cwd()}/${dir}/penta.js`));
const wasm = readFileSync(`${dir}/penta_web_bg.wasm`);
generated.initSync({ module: wasm });

/** The fastest of `runs` runs of `work`, in milliseconds. */
function best(runs, work) {
  let fastest = Infinity;
  for (let run = 0; run < runs; run++) {
    const start = performance.now();
    work();
    fastest = Math.min(fastest, performance.now() - start);
  }
  return fastest;
}

const ascii = "x".repeat(10_000_000);
const wide = "日本語".repeat(1_000_000);
const names = Array.from({ length: 200_000 }, (_, at) => `item ${at}`);

const scenarios = [
  {
    name: "scalar calls (1,000,000)",
    ours: () => {
      let sum = 0;
      for (let i = 0; i < 1_000_000; i++) sum += generated.benchAdd(i, 1);
      return sum;
    },
    theirs: () => {
      let sum = 0;
      for (let i = 0; i < 1_000_000; i++) sum += generated.w_add(i, 1);
      return sum;
    },
  },
  {
    name: "enum calls (1,000,000)",
    ours: () => {
      let tool = generated.BenchTool.Selection;
      for (let i = 0; i < 1_000_000; i++) tool = generated.benchTool(tool, i % 3);
      return tool;
    },
    theirs: () => {
      let tool = generated.WTool.Selection;
      for (let i = 0; i < 1_000_000; i++) tool = generated.w_tool(tool, i % 3);
      return tool;
    },
  },
  {
    name: "records of numbers (200,000)",
    ours: () => {
      let sum = 0;
      for (let i = 0; i < 200_000; i++) {
        const point = generated.benchPoint({ x: i, y: 2, id: 3 });
        sum += point.x + point.y + point.id;
      }
      return sum;
    },
    theirs: () => {
      let sum = 0;
      for (let i = 0; i < 200_000; i++) {
        const point = generated.w_point(new generated.WPoint(i, 2, 3));
        sum += point.x + point.y + point.id;
        point.free();
      }
      return sum;
    },
  },
  {
    name: "short strings (200,000)",
    ours: () => {
      let length = 0;
      for (let i = 0; i < 200_000; i++) length += generated.benchText("short text, 20 ch.").length;
      return length;
    },
    theirs: () => {
      let length = 0;
      for (let i = 0; i < 200_000; i++) length += generated.w_text("short text, 20 ch.").length;
      return length;
    },
  },
  {
    name: "10 MB ASCII",
    ours: () => generated.benchText(ascii).length,
    theirs: () => generated.w_text(ascii).length,
  },
  {
    name: "3M non-ASCII characters",
    ours: () => generated.benchText(wide).length,
    theirs: () => generated.w_text(wide).length,
  },
  {
    name: "200,000 records with text",
    ours: () => {
      const items = names.map((name, id) => ({ id: BigInt(id), name, value: id / 3 }));
      let sum = 0;
      for (const item of generated.benchItems(items)) sum += item.name.length + item.value;
      return sum;
    },
    theirs: () => {
      const items = names.map((name, id) => new generated.WItem(BigInt(id), name, id / 3));
      let sum = 0;
      for (const item of generated.w_items(items)) {
        sum += item.name.length + item.value;
        item.free();
      }
      return sum;
    },
  },
];

let slower = false;
console.log(
  `${"".padEnd(32)}${"ours ms".padStart(10)}${"wasm-bindgen ms".padStart(18)}${"ratio".padStart(8)}`,
);
for (const { name, ours, theirs } of scenarios) {
  // A first run of each warms up the JIT and grows the memory.
  ours();
  theirs();
  const mine = best(5, ours);
  const other = best(5, theirs);
  const ratio = mine / other;
  if (ratio > 1.1) slower = true;
  console.log(
    `${name.padEnd(32)}${mine.toFixed(1).padStart(10)}${other.toFixed(1).padStart(18)}${ratio.toFixed(2).padStart(8)}${ratio > 1.1 ? "  SLOWER" : ""}`,
  );
}
process.exit(slower ? 1 : 0);
