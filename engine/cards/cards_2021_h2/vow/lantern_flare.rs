// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern Flare {1}{W}
//! Instant
//!
//! Cleave {X}{R}{W} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Lantern Flare deals X damage to target creature or planeswalker and you gain X life. [X is the
//! number of creatures you control.]
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

const CREATURE_OR_PLANESWALKER: TargetSpec =
    TargetSpec::permanent(Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)));

/// Lantern Flare deals `amount` damage to its target and you gain that much life.
const fn flare(amount: Amount) -> [Effect; 2] {
    [
        Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount,
        },
        Effect::GainLife {
            player: you(),
            amount,
        },
    ]
}

pub static CARD: CardDef = Printed::LanternFlare
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&CREATURE_OR_PLANESWALKER)
            .effect(&sequence(&flare(CREATURES))),
        Ability::spell()
            .target(&CREATURE_OR_PLANESWALKER)
            .effect(&sequence(&flare(Amount::X))),
    ])
    .casting(&[CastingOption::cleave(mana("{X}{R}{W}"), 1)])
    .card();
