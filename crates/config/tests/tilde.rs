use config::expand_tilde;
use std::path::PathBuf;

#[test]
fn expands_leading_tilde_to_home() {
    let home = std::env::var("HOME").unwrap();
    assert_eq!(
        expand_tilde("~/.prompts"),
        PathBuf::from(home).join(".prompts")
    );
}

#[test]
fn leaves_absolute_path_untouched() {
    assert_eq!(expand_tilde("/etc/prompts"), PathBuf::from("/etc/prompts"));
}

#[test]
fn leaves_bare_tilde_in_middle_untouched() {
    // Only a *leading* ~/ expands; embedded ~ is a literal.
    assert_eq!(expand_tilde("/a/~/b"), PathBuf::from("/a/~/b"));
}
