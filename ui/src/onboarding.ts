import { invoke } from "@tauri-apps/api/core";

const openSettings = document.getElementById(
  "open-settings",
) as HTMLButtonElement;
const iveEnabled = document.getElementById("ive-enabled") as HTMLButtonElement;
const hint = document.getElementById("hint") as HTMLParagraphElement;

openSettings.addEventListener("click", () => {
  // Triggers the native macOS permission dialog. Its "Open System Settings"
  // button takes the user to the Accessibility pane (where this app is now
  // listed) and dismisses itself — so no system dialog is left lingering.
  void invoke("request_accessibility").catch((e) => {
    console.error("request_accessibility failed", e);
    hint.textContent = "Couldn't open the permission prompt — open System Settings manually.";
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
