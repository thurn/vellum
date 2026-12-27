// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Battle Rage {1}{R}
//! Instant
//!
//! Target creature gains double strike until end of turn.
//! Ferocious — That creature also gains trample until end of turn if you control a creature with
//! power 4 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEROCIOUS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::TemurBattleRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            if_then(
                FEROCIOUS,
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Ferocious")])
    .card();
