import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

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
    const granted = await invoke<boolean>("recheck_accessibility");
    if (granted) {
      // Grant is live — dismiss. The overlay stays hidden until the hotkey.
      await getCurrentWindow().hide();
    } else {
      hint.textContent =
        "Not detected yet. Toggle prompt-launcher on in Settings, then try again.";
    }
  } catch (e) {
    console.error("recheck_accessibility failed", e);
    hint.textContent = "Couldn't re-check the permission — try again.";
  }
});

console.log("onboarding boot ok");
