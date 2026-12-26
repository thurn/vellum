//! The solver and independent enumeration must offer the same choices when one flier
//! suffices, even with a second requirement or a restriction on another attacker.

use super::{
    Ability, CardDef, Face, Filter, Governed, Keywords, Objects, Players, RuleChange, Types, When,
    check_seeded_boards, permanents,
};

pub(super) static NEEDS_FLIER: CardDef = vellum_card::definition::card(
    "NeedsFlier",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::RequireBlock {
                attackers: Objects::This,
                blockers: &permanents(Filter::Keywords(Keywords::FLYING)),
            },
            when: When::AsUsual,
        })],
        ..Face::EMPTY
    }],
);

#[test]
fn one_matching_blocker_suffices() {
    check_seeded_boards(
        &[
            "Vanilla",
            "NeedsFlier",
            "Flier",
            "Lured",
            "Menace",
            "ShyFlier",
            "Prey",
            "Guard",
        ],
        3,
    );
}
