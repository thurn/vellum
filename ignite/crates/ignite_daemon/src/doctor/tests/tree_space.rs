//! The warning about a tree space that the volume has no room for.
use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::fleet::{Auto, TreeSettings, TreeSpace};

use super::*;
use crate::trees::VolumeUse;

#[test]
fn doctor_warns_when_the_tree_space_and_other_files_exceed_the_volume() {
    let volume = VolumeUse {
        root: "/repo/trees".into(),
        total: 1000 * BYTES_PER_GB,
        outside: 435 * BYTES_PER_GB,
    };
    let finding = |space| {
        let settings = TreeSettings {
            tree_space_gb: Some(space),
            ..TreeSettings::default()
        };
        trees::overcommit(&settings, &volume)
    };
    let warning = finding(TreeSpace::Gigabytes(700)).unwrap();
    assert!(warning.ok && warning.warning, "{warning:?}");
    let line = warning.line();
    for part in [
        "tree-space-gb is 700",
        "435 GB of the 1000 GB volume",
        "--tree-space-gb 565",
    ] {
        assert!(line.contains(part), "{line}");
    }
    assert_eq!(finding(TreeSpace::Gigabytes(565)), None);
    assert_eq!(finding(TreeSpace::Automatic(Auto::Auto)), None);
}
