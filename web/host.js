// What the game needs from the page: the saved best score, and resuming the
// current wave after the page is updated. The Rust side is src/host.rs.
{
  const KEY = "lanternBest"; // same key as the TypeScript version
  let snap = null, resume = null;
  miniquad_add_plugin({
    name: "lantern_host",
    version: 1,
    register_plugin(imports) {
      Object.assign(imports.env, {
        lc_best_load() { try { return Number(localStorage.getItem(KEY)) || 0; } catch { return 0; } },
        lc_best_save(v) { try { localStorage.setItem(KEY, String(v)); } catch { /* storage is optional */ } },
        lc_snapshot(wave, score, homes) { snap = wave ? { wave, score, homes } : null; },
        lc_resume(field) { return resume?.[["wave", "score", "homes"][field]] ?? 0; },
      });
    },
  });
  const hot = window.claude?.hot;
  const start = (d) => { if (["wave", "score", "homes"].every((k) => Number.isFinite(d?.[k]))) resume = d; };
  hot?.snapshot?.(() => snap ?? {});
  if (hot?.ready) hot.ready(start); else start(hot?.data);
}

// macroquad's own load() fetches a separate .wasm file. Here it is part of the
// page, so the game also runs when the file is opened straight from disk.
async function boot(base64) {
  const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
  register_plugins(plugins);
  const module = await WebAssembly.compile(bytes);
  add_missing_functions_stabs(module);
  const { exports } = await WebAssembly.instantiate(module, importObject);
  wasm_memory = exports.memory;
  wasm_exports = exports;
  init_plugins(plugins);
  exports.main();
}
