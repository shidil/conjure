import { invoke } from "@tauri-apps/api/core";

const openSettings = document.getElementById(
  "open-settings",
) as HTMLButtonElement;
const iveEnabled = document.getElementById("ive-enabled") as HTMLButtonElement;
const hint = document.getElementById("hint") as HTMLParagraphElement;

openSettings.addEventListener("click", () => {
  void invoke("open_accessibility_settings").catch((e) => {
    console.error("open_accessibility_settings failed", e);
    hint.textContent = "Couldn't open System Settings — open it manually.";
  });
});

iveEnabled.addEventListener("click", async () => {
  try {
    // recheck_accessibility hides this window Rust-side when the grant is live
    // (window.hide() from JS is capability-gated; the app routes window ops
    // through Rust commands). We only need to react to the not-yet-granted case.
    const granted = await invoke<boolean>("recheck_accessibility");
    if (!granted) {
      hint.textContent =
        "Not detected yet. Toggle prompt-launcher on in Settings, then try again.";
    }
  } catch (e) {
    console.error("recheck_accessibility failed", e);
    hint.textContent = "Couldn't re-check the permission — try again.";
  }
});

console.log("onboarding boot ok");
