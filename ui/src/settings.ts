import { invoke } from "@tauri-apps/api/core";

// Matches the Rust `config::Config` shape (see crates/config/src/lib.rs).
// Serde uses the snake_case field names declared there; serde_json preserves
// them when crossing the Tauri bridge, so the JSON we send back round-trips
// straight through `set_config`.
type Config = {
  hotkey: { modifiers: string[]; key: string };
  storage: { prompts_path: string };
  advanced: { focus_settle_ms: number };
};

type SetConfigResult = { restart_required: boolean };

const form = document.getElementById("settings-form") as HTMLFormElement;
const status = document.getElementById("status") as HTMLParagraphElement;

const MOD_FIELDS: Record<string, string> = {
  "mod-super": "super",
  "mod-shift": "shift",
  "mod-alt": "alt",
  "mod-control": "control",
};

function getField(name: string): HTMLInputElement {
  return form.elements.namedItem(name) as HTMLInputElement;
}

function setStatus(text: string, kind: "ok" | "err" | "warn" = "ok") {
  status.textContent = text;
  status.dataset.kind = kind;
}

function fillForm(cfg: Config) {
  for (const [field, token] of Object.entries(MOD_FIELDS)) {
    getField(field).checked = cfg.hotkey.modifiers.includes(token);
  }
  getField("key").value = cfg.hotkey.key;
  getField("prompts_path").value = cfg.storage.prompts_path;
  getField("focus_settle_ms").value = String(cfg.advanced.focus_settle_ms);
}

function readForm(): Config {
  const modifiers = Object.entries(MOD_FIELDS)
    .filter(([field]) => getField(field).checked)
    .map(([, token]) => token);
  return {
    hotkey: { modifiers, key: getField("key").value.trim() || "Space" },
    storage: {
      prompts_path: getField("prompts_path").value.trim() || "~/.prompts",
    },
    advanced: {
      focus_settle_ms:
        Number.parseInt(getField("focus_settle_ms").value, 10) || 150,
    },
  };
}

async function load() {
  try {
    const cfg = await invoke<Config>("get_config");
    fillForm(cfg);
  } catch (e) {
    console.error("get_config failed", e);
    setStatus(`Couldn't load config: ${e}`, "err");
  }
}

form.addEventListener("submit", async (ev) => {
  ev.preventDefault();
  setStatus("Saving…");
  try {
    const result = await invoke<SetConfigResult>("set_config", {
      cfg: readForm(),
    });
    setStatus(
      result.restart_required
        ? "Saved — restart Conjure for some changes to apply."
        : "Saved.",
      result.restart_required ? "warn" : "ok",
    );
  } catch (e) {
    console.error("set_config failed", e);
    setStatus(`Save failed: ${e}`, "err");
  }
});

void load();
console.log("settings boot ok");
