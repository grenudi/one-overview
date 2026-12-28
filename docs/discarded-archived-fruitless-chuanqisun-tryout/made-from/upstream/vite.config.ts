import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { defineConfig, type Plugin } from "vite";

const MEDIAPIPE_WASM_DIR = resolve(import.meta.dirname, "node_modules/@mediapipe/tasks-vision/wasm");
const MEDIAPIPE_WASM_FILES = ["vision_wasm_internal.js", "vision_wasm_internal.wasm"] as const;

function mediapipeWasmPlugin(): Plugin {
  let base = "/";

  return {
    name: "mediapipe-wasm-assets",
    configResolved(config) {
      base = config.base.endsWith("/") ? config.base : `${config.base}/`;
    },
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const pathname = (req.url ?? "").split("?")[0];
        const prefixes = [`${base}mediapipe/wasm/`, "/mediapipe/wasm/"];
        const matchedPrefix = prefixes.find((prefix) => pathname.startsWith(prefix));
        if (!matchedPrefix) return next();

        const file = pathname.slice(matchedPrefix.length);
        if (!(MEDIAPIPE_WASM_FILES as readonly string[]).includes(file)) return next();

        res.setHeader("Content-Type", file.endsWith(".wasm") ? "application/wasm" : "application/javascript; charset=utf-8");
        res.end(readFileSync(resolve(MEDIAPIPE_WASM_DIR, file)));
      });
    },
    generateBundle() {
      for (const file of MEDIAPIPE_WASM_FILES) {
        this.emitFile({
          type: "asset",
          fileName: `mediapipe/wasm/${file}`,
          source: readFileSync(resolve(MEDIAPIPE_WASM_DIR, file)),
        });
      }
    },
  };
}

export default defineConfig({
  base: "/continuous-ui/",
  plugins: [mediapipeWasmPlugin()],
  build: {
    rollupOptions: {
      input: {
        main: resolve(import.meta.dirname, "index.html"),
        soundboard: resolve(import.meta.dirname, "soundboard.html"),
      },
    },
  },
});
