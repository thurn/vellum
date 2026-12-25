// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Darigaaz {1}{R}
//! Sorcery
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Breath of Darigaaz deals 1 damage to each creature without flying and each player. If this spell
//! was kicked, it deals 4 damage to each creature without flying and each player instead.
// End of the generated card header.
// Provisional (unread 4940a591b685, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfDarigaaz
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            amount: Amount::Fixed(4),
        },
        &Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            amount: Amount::Fixed(1),
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
