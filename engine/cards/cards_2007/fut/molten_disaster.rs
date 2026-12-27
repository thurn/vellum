// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Disaster {X}{R}{R}
//! Sorcery
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! If this spell was kicked, it has split second. (As long as this spell is on the stack, players
//! can't cast spells or activate abilities that aren't mana abilities.)
//! Molten Disaster deals X damage to each creature without flying and each player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If this spell was kicked".
const KICKED: Condition = Condition::Paid(CastingKind::Kicker);

pub static CARD: CardDef = Printed::MoltenDisaster
    .abilities(&[
        Ability::split_second_if(&KICKED),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            amount: Amount::X,
        }),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
