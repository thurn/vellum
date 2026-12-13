use super::*;

#[test]
fn the_qualified_prefix_supplies_its_product_paths_even_without_a_restart() {
    let world = World::new();
    let ctx = world.ctx("local");
    let verifier = world.verifier();
    let base = world.master();
    let mut last = base.clone();
    for (sha, subject, path) in [
        ("bbbb000", "feat: add a command", "src/main.rs"),
        ("cccc000", "feat: add a sample", "misc/main.rs"),
        ("dddd000", "test: add a test", "src/main.rs"),
        ("eeee000", "fix: expected output", "src/tests/golden.txt"),
        ("ffff000", "fix: helper", "src/harness/check.rs"),
    ] {
        world.work.add_landing(sha, &[sha], &[path]);
        let current = commit(sha);
        world.git.set_subject(&current, subject);
        world.git.set_changed(&last, &current, &[path]);
        last = current;
    }
    let classes = || {
        verifier
            .promoted_commits(&ctx, &base, &last)
            .unwrap()
            .into_iter()
            .map(|e| e.product)
            .collect::<Vec<_>>()
    };
    assert_eq!(classes(), vec![None; 5]);
    let paths = r#"[repository]
product_paths = ["src/**"]
test_paths = ["src/tests/**"]
harness_paths = ["src/harness/**"]"#;
    world
        .git
        .set_file(&last, "ignite.toml", &CONFIG.replace("[repository]", paths));
    assert_eq!(
        classes(),
        vec![
            Some(true),
            Some(false),
            Some(false),
            Some(false),
            Some(false)
        ]
    );
    world.git.set_file(&last, "ignite.toml", CONFIG);
    assert_eq!(classes(), vec![None; 5]);
}
