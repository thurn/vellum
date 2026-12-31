//! What a view says of a creature that an effect makes assign no combat damage.

use crate::common::views;
use vellum_cards::names;
use vellum_session::protocol::{Combat, PlayerView};

/// How many attacking Keepers of Tresserhorn `view` marks, of how many attack.
fn marked(view: &PlayerView) -> (usize, usize) {
    let keepers: Vec<_> = (view.objects.iter())
        .filter(|o| o.name.as_deref() == Some(names::KEEPER_OF_TRESSERHORN))
        .filter(|o| matches!(o.combat, Some(Combat::Attacking { .. })))
        .collect();
    let marked = keepers.iter().filter(|o| o.assigns_no_combat_damage);
    (marked.count(), keepers.len())
}

/// Each Keeper is marked as its own ability resolves, for both players, and never the attacker
/// beside them, which still deals its damage.
#[test]
fn each_attacker_is_marked_as_its_own_ability_resolves() {
    let scenario = (vellum_cards::scenarios().iter())
        .filter(|&&(name, _)| name == names::KEEPER_OF_TRESSERHORN)
        .flat_map(|&(_, scenarios)| scenarios)
        .find(|scenario| scenario.name.starts_with("two unblocked"))
        .expect("the card has the scenario");
    let frames = views(scenario, |_, _, _| {});
    for seat in [0, 1] {
        let mut seen: Vec<_> = (frames.iter())
            .map(|pair| marked(&pair[seat]))
            .filter(|&(_, attacking)| attacking == 2)
            .map(|(marked, _)| marked)
            .collect();
        seen.dedup();
        assert_eq!(seen, [0, 1, 2]);
        assert!((frames.iter()).all(|pair| {
            (pair[seat].objects.iter())
                .filter(|o| o.assigns_no_combat_damage)
                .all(|o| o.name.as_deref() == Some(names::KEEPER_OF_TRESSERHORN))
        }));
    }
}
