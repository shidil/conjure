// AXIsProcessTrusted lives in the ApplicationServices umbrella framework
// (HIServices). It takes no arguments and returns a Boolean reporting whether
// this process is in the Accessibility allow-list. The framework is linked in
// build.rs (`cargo:rustc-link-lib=framework=ApplicationServices`).
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

/// True if this process has been granted macOS Accessibility (synthetic-event
/// delivery) permission. Synthetic Cmd+V is silently dropped without it — the
/// load-bearing reason the onboarding flow exists.
pub fn is_accessibility_granted() -> bool {
    // SAFETY: AXIsProcessTrusted takes no args, returns a Boolean, touches no
    // shared mutable state, and is safe to call from any thread.
    unsafe { AXIsProcessTrusted() }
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
}
