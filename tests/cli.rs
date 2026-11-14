use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "fabric-lab-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn artifacts_repeat_exactly_and_existing_runs_are_preserved() {
    let temp = Temp::new();
    let first = temp.0.join("first");
    let second = temp.0.join("second");
    for path in [&first, &second] {
        let output = Command::new(env!("CARGO_BIN_EXE_fabric-lab"))
            .args(["benchmark", "--out"])
            .arg(path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    for name in ["inputs.json", "results.json", "summary.md", "COMPLETE"] {
        assert_eq!(
            fs::read(first.join(name)).unwrap(),
            fs::read(second.join(name)).unwrap()
        );
    }
    assert_eq!(fs::metadata(first.join("COMPLETE")).unwrap().len(), 0);
    let before = fs::read(first.join("results.json")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fabric-lab"))
        .args(["benchmark", "--out"])
        .arg(&first)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(fs::read(first.join("results.json")).unwrap(), before);
}
#[test]
fn invalid_arguments_and_missing_parent_create_no_output() {
    let temp = Temp::new();
    let invalid = temp.0.join("invalid");
    let output = Command::new(env!("CARGO_BIN_EXE_fabric-lab"))
        .args(["benchmark", "--out"])
        .arg(&invalid)
        .arg("extra")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(!invalid.exists());
    let parent = temp.0.join("missing");
    let output = Command::new(env!("CARGO_BIN_EXE_fabric-lab"))
        .args(["benchmark", "--out"])
        .arg(parent.join("run"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!parent.exists());
}
