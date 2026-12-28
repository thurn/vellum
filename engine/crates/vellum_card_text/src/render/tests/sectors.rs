//! Space sculptor's reminder text and what cards say of the sectors.

use crate::continuous::{Duration, Governed, RuleChange, When};
use crate::prelude::*;
use crate::render::render_ability;

#[test]
fn a_sector_of_your_choice_is_said_with_what_happens_to_its_creatures() {
    static COUNTERS: Effect = sequence(&[
        CHOOSE_SECTOR,
        add_counters(those(), CounterKind::PlusOne, 1),
    ]);
    static DESTROY: Effect = sequence(&[CHOOSE_SECTOR, destroy(those())]);
    static EXILE: Effect = sequence(&[CHOOSE_SECTOR, exile(those())]);
    let said = |effect: &'static Effect| render_ability(&Ability::spell().effect(effect));
    assert_eq!(
        said(&COUNTERS),
        "Put a +1/+1 counter on each creature in the sector of your choice."
    );
    assert_eq!(
        said(&DESTROY),
        "Destroy all creatures in the sector of your choice."
    );
    assert!(
        said(&EXILE).starts_with("Choose a sector."),
        "{}",
        said(&EXILE)
    );
}

#[test]
fn blocks_within_a_sector_are_said_for_a_turn_or_for_good() {
    static RULE: RuleChange = RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockSameSector,
        when: When::AsUsual,
    };
    static THIS_TURN: Effect = change_rule(&RULE, Duration::EndOfTurn);
    assert_eq!(
        render_ability(&Ability::spell().effect(&THIS_TURN)),
        "Creatures in each sector can be blocked this turn only by creatures in the same sector."
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&RULE)),
        "Creatures in each sector can be blocked only by creatures in the same sector."
    );
}

#[test]
fn space_sculptor_has_a_line_of_its_own_that_names_the_card() {
    static CARD: CardDef = crate::card(
        "Test Sculptor",
        &[Face {
            name: "Test Sculptor",
            ..Face::EMPTY
        }
        .types(Types::ARTIFACT)
        .keywords(Keywords::SPACE_SCULPTOR)],
    );
    assert_eq!(
        crate::render::render(&CARD),
        "Space sculptor (Test Sculptor divides the battlefield into alpha, beta, and gamma \
         sectors. If a creature isn't assigned to a sector, its controller assigns it to one. \
         Opponents assign first.)"
    );
}
