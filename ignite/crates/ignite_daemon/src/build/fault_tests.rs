//! Which failed builds are the machine's fault.

use super::*;
use crate::build::NOT_STARTED;

#[test]
fn only_a_failure_the_source_cannot_cause_is_the_machines() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-build-fault-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let output = dir.join("build.txt");
    let compile = "error[E0308]: mismatched types\nerror: could not compile `app` (lib)\n";
    for (text, machine) in [
        (format!("{NOT_STARTED}stopped waiting to build app\n"), true),
        (
            "error: linking failed: No space left on device\n".to_owned(),
            true,
        ),
        (compile.to_owned(), false),
        // The source line the compiler quotes happens to name a signal.
        (format!("{compile}5 | let SIGKILL: u8 = \"\";\n"), false),
        ("cannot build app: no such product\n".to_owned(), false),
        (String::new(), false),
    ] {
        fs::write(&output, &text).unwrap();
        assert_eq!(failed_by_machine(&output), machine, "{text}");
    }
    let _ = fs::remove_dir_all(&dir);
    assert!(!failed_by_machine(&output), "a missing file proves nothing");
}
