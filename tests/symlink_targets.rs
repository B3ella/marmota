//! Exercise relative archive and symlink paths through the real CLI (#205).

use chrono::NaiveDate;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "marmota-symlink-targets-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("notes")).unwrap();
        fs::create_dir(path.join("links")).unwrap();
        fs::create_dir(path.join("home")).unwrap();
        fs::write(path.join("template.md"), "Synthetic daily note\n").unwrap();
        Self(path)
    }

    fn run(&self, archive: &Path, link: &Path) {
        let config = BTreeMap::from([
            ("template", "template.md"),
            ("archive", archive.to_str().unwrap()),
            ("symlink", link.to_str().unwrap()),
        ]);
        fs::write(
            self.0.join("config.toml"),
            toml::to_string(&config).unwrap(),
        )
        .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_marmota"))
            .current_dir(&self.0)
            .env("HOME", self.0.join("home"))
            .args(["--config-path", "config.toml"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn generated_note(&self) -> PathBuf {
        // The older-note fixture and any regular file named today.md are not today's note.
        let notes: Vec<_> = fs::read_dir(self.0.join("notes"))
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| {
                entry.file_type().unwrap().is_file()
                    && entry.file_name() != "2000-01-01.md"
                    && entry
                        .file_name()
                        .to_str()
                        .is_some_and(|name| NaiveDate::parse_from_str(name, "%Y-%m-%d.md").is_ok())
            })
            .map(|entry| entry.path())
            .collect();
        assert_eq!(notes.len(), 1);
        notes.into_iter().next().unwrap()
    }

    fn assert_resolves_to_note(&self, link: &Path) {
        let path = self.0.join(link);
        let target = fs::read_link(&path).unwrap();
        let note = self.generated_note();
        assert_eq!(
            fs::canonicalize(&path).ok(),
            Some(fs::canonicalize(&note).unwrap()),
            "symlink {path:?} stores {target:?}, not a path to {note:?}"
        );
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn relative_archive_link_in_archive_directory() {
    let fixture = Fixture::new();
    let link = Path::new("notes/today.md");
    fixture.run(Path::new("notes/"), link);
    fixture.assert_resolves_to_note(link);
}

#[test]
fn relative_archive_link_in_different_directory() {
    let fixture = Fixture::new();
    let link = Path::new("links/today.md");
    fixture.run(Path::new("notes/"), link);
    fixture.assert_resolves_to_note(link);
}

#[test]
fn relative_archive_with_absolute_link_path() {
    let fixture = Fixture::new();
    let link = fixture.0.join("links/today.md");
    fixture.run(Path::new("notes/"), &link);
    fixture.assert_resolves_to_note(&link);
}

#[test]
fn absolute_archive_and_link_in_archive_or_other_directory() {
    for name in ["notes/today.md", "links/today.md"] {
        let fixture = Fixture::new();
        let link = Path::new(name);
        fixture.run(&fixture.0.join("notes"), link);
        fixture.assert_resolves_to_note(link);
    }
}

#[test]
fn relative_archive_link_in_current_directory() {
    let fixture = Fixture::new();
    let link = Path::new("today.md");
    fixture.run(Path::new("notes/"), link);
    fixture.assert_resolves_to_note(link);
}

#[test]
fn replacing_old_daily_link_keeps_old_note_and_resolves_new_note() {
    let fixture = Fixture::new();
    let old = fixture.0.join("notes/2000-01-01.md");
    fs::write(&old, "old note").unwrap();
    let link = Path::new("links/today.md");
    symlink("../notes/2000-01-01.md", fixture.0.join(link)).unwrap();
    fixture.run(Path::new("notes/"), link);
    assert_eq!(fs::read_to_string(old).unwrap(), "old note");
    fixture.assert_resolves_to_note(link);
}

#[test]
fn relative_archive_does_not_replace_regular_file_or_foreign_link() {
    let fixture = Fixture::new();
    let regular = Path::new("links/regular.md");
    fs::write(fixture.0.join(regular), "keep regular file").unwrap();
    fixture.run(Path::new("notes/"), regular);
    assert_eq!(
        fs::read_to_string(fixture.0.join(regular)).unwrap(),
        "keep regular file"
    );
    assert!(!fixture.0.join(regular).is_symlink());

    let foreign = Path::new("links/foreign.md");
    fs::write(fixture.0.join("other.md"), "keep foreign target").unwrap();
    symlink("../other.md", fixture.0.join(foreign)).unwrap();
    fixture.run(Path::new("notes/"), foreign);
    assert_eq!(
        fs::read_link(fixture.0.join(foreign)).unwrap(),
        Path::new("../other.md")
    );
    assert_eq!(
        fs::read_to_string(fixture.0.join(foreign)).unwrap(),
        "keep foreign target"
    );
}
