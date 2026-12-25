// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare of Fortitude {2}{W}{W}
//! Instant
//!
//! You may sacrifice a nontoken white creature rather than pay this spell's mana cost.
//! Until end of turn, your life total can't change, and permanents you control gain hexproof and
//! indestructible.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlareOfFortitude
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::LIFE_CANT_CHANGE),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        modify(
            permanents(yours()),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::All(&[
            creature(),
            nontoken(),
            Filter::Colors(Colors::WHITE),
        ]))],
    }])
    .card();
