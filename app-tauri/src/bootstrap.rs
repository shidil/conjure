use prompt_store::FsPromptStore;

/// The three bundled example prompts, embedded at compile time via `include_str!`
/// so they ship inside the binary (no runtime asset path to resolve). Each tuple
/// is `(relative path under the prompts root, file contents)`.
const EXAMPLES: &[(&str, &str)] = &[
    (
        "shared/quick-summarize.md",
        include_str!("../assets/example-prompts/shared/quick-summarize.md"),
    ),
    (
        "claude/code-review.md",
        include_str!("../assets/example-prompts/claude/code-review.md"),
    ),
    (
        "shared/explain-this-error.md",
        include_str!("../assets/example-prompts/shared/explain-this-error.md"),
    ),
];

/// Seed the prompt library with bundled examples when it's empty. Triggered on
/// emptiness (NOT dir-existence) because `FsPromptStore::new` already
/// `create_dir_all`s the root, so "dir missing" is never observable here — by
/// the time we could check, the constructor has made it. Emptiness is also the
/// correct semantic: a user who deleted every prompt gets examples back, while a
/// user with even one prompt is never touched.
///
/// Best-effort: a write error is returned for the caller to log, but it must not
/// brick app launch — the user can still hand-author prompts.
pub fn bootstrap_examples_if_empty(store: &FsPromptStore) -> std::io::Result<()> {
    if !store.list().is_empty() {
        return Ok(());
    }
    let root = store.root();
    for (rel, contents) in EXAMPLES {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, contents)?;
    }
    Ok(())
}

/// True if `path` looks like one of the bundled example relative paths. Test-only
/// helper, kept next to the data it mirrors.
#[cfg(test)]
fn is_example_rel(path: &str) -> bool {
    EXAMPLES.iter().any(|(rel, _)| *rel == path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn empty_store() -> (TempDir, FsPromptStore) {
        let dir = TempDir::new().expect("temp dir");
        let store = FsPromptStore::new(dir.path().to_path_buf()).expect("open store");
        assert!(store.list().is_empty(), "fresh store should be empty");
        (dir, store)
    }

    #[test]
    fn seeds_three_examples_into_empty_store() {
        let (dir, store) = empty_store();
        bootstrap_examples_if_empty(&store).expect("bootstrap ok");

        // Files landed at their expected relative paths.
        for (rel, _) in EXAMPLES {
            let path = dir.path().join(rel);
            assert!(path.is_file(), "expected {rel} to exist after bootstrap");
            assert!(is_example_rel(rel));
        }

        // The library now lists exactly the three examples, each parsing cleanly
        // with a non-empty title and body (guards against shipping a malformed
        // frontmatter example).
        let prompts = store.list();
        assert_eq!(prompts.len(), 3, "exactly three examples seeded");
        for p in &prompts {
            assert!(!p.frontmatter.title.is_empty(), "{} has a title", p.id);
            assert!(!p.body.trim().is_empty(), "{} has a body", p.id);
        }
    }

    #[test]
    fn is_a_noop_when_library_already_has_prompts() {
        let (dir, store) = empty_store();
        bootstrap_examples_if_empty(&store).expect("first bootstrap ok");
        assert_eq!(store.list().len(), 3);

        // Mutate one example's body, then re-run: a non-empty library must not be
        // re-seeded or overwritten.
        let touched = dir.path().join("claude/code-review.md");
        let edited = "---\ntitle: \"Code review\"\ntags: [claude, review]\n---\n\nEDITED BY USER\n";
        fs::write(&touched, edited).expect("edit example");

        bootstrap_examples_if_empty(&store).expect("second bootstrap ok");

        assert_eq!(
            store.list().len(),
            3,
            "count unchanged on non-empty library"
        );
        let after = fs::read_to_string(&touched).expect("read edited example");
        assert_eq!(after, edited, "user edit must be preserved, not clobbered");
    }
}
