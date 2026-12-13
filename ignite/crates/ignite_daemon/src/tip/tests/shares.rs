use super::*;

#[test]
fn the_committed_family_switch_enables_rolls_back_and_reenables_the_same_daemon() {
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    for (sha, on) in [("bbbb001", true), ("bbbb002", false), ("bbbb003", true)] {
        let tip = commit(sha);
        world.land(&tip);
        let config = CONFIG.replace(
            "[gate]",
            &format!("[gate]\nzero_extra_builds=true\nfamily_shares={on}"),
        );
        world.git.set_file(
            &tip,
            "ignite.toml",
            &format!("{config}\n[candidate]\nenabled=true\ncanonical_hosts.linux=\"local\""),
        );
        assert!(crate::manifests::candidate_policy_changed(&ctx));
        crate::manifests::refresh_tip_policy(&mut ctx);
        assert_eq!(ctx.config.family_shares(), on);
        assert!(!crate::manifests::candidate_policy_changed(&ctx));
    }
}
