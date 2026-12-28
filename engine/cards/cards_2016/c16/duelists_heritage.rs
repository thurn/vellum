// Generated from the card store by `just card header`: notes go below the end marker.
//! Duelist's Heritage {2}{W}
//! Enchantment
//!
//! Whenever one or more creatures attack, you may have target attacking creature gain double strike
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelistsHeritage
    .abilities(&[Ability::triggered(
        &const {
            Trigger::attack_with(
                Players::EachPlayer,
                Filter::Types(Types::CREATURE),
                Declared::at_least(1),
            )
        },
    )
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
    ))
    .effect(&may(
        you(),
        &modify(
            target(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
