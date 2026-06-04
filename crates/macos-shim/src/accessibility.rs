use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::{CFString, CFStringRef};

// AXIsProcessTrusted / AXIsProcessTrustedWithOptions live in the
// ApplicationServices umbrella framework (HIServices). The framework is linked
// in build.rs (`cargo:rustc-link-lib=framework=ApplicationServices`); the CF
// types come from the core-foundation crate (which links CoreFoundation).
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    // CFStringRef key for the options dict. Setting it to true makes macOS show
    // the system Accessibility prompt AND register this app into the
    // Accessibility list so the user can toggle it on.
    static kAXTrustedCheckOptionPrompt: CFStringRef;
}

/// True if this process has been granted macOS Accessibility (synthetic-event
/// delivery) permission. Synthetic Cmd+V is silently dropped without it — the
/// load-bearing reason the onboarding flow exists. This is the *silent* check:
/// it reads state without prompting or registering the app. Used by the
/// `recheck_accessibility` command after the user toggles the setting.
pub fn is_accessibility_granted() -> bool {
    // SAFETY: AXIsProcessTrusted takes no args, returns a Boolean, touches no
    // shared mutable state, and is safe to call from any thread.
    unsafe { AXIsProcessTrusted() }
}

/// Request the Accessibility grant: shows the native system prompt and —
/// crucially — registers this app into System Settings ▸ Privacy & Security ▸
/// Accessibility so the user can actually toggle it on. Returns the *current*
/// trust state (`false` until the user grants it).
///
/// Without this call, a freshly-installed app never appears in the Accessibility
/// list, so the onboarding "Open Settings" deep-link lands on an empty pane and
/// the user has no way to enable the permission — observed in the Phase 6 smoke.
/// The silent [`is_accessibility_granted`] does not register the app.
pub fn prompt_accessibility_grant() -> bool {
    // SAFETY: kAXTrustedCheckOptionPrompt is a framework-provided CFStringRef
    // constant; we wrap it under the get rule (no ownership transfer). The dict
    // is built from retained CF types and released when `options` drops.
    unsafe {
        let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
        let value = CFBoolean::true_value();
        let options = CFDictionary::from_CFType_pairs(&[(key.as_CFType(), value.as_CFType())]);
        AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compile/link/callable smoke guard — NOT a behavioral assertion. The grant
    /// reflects real OS state (whether this test binary is in the Accessibility
    /// allow-list), so we can't assert a fixed value; we only prove the FFI symbol
    /// links and the fn returns a `bool`. Real verification is the Phase 6 manual
    /// fresh-install smoke.
    #[test]
    fn is_accessibility_granted_is_callable() {
        let _: bool = is_accessibility_granted();
    }

    /// Link guard only — we deliberately DON'T call `prompt_accessibility_grant`
    /// here: the prompting variant pops a system dialog when ungranted, which has
    /// no place in `cargo test`. Taking its address proves the symbol links.
    #[test]
    fn prompt_accessibility_grant_is_linkable() {
        let _f: fn() -> bool = prompt_accessibility_grant;
    }
}
