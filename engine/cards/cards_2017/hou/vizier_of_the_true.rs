// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of the True {3}{W}
//! Creature — Human Cleric, 3/2
//!
//! You may exert this creature as it attacks. (It won't untap during your next untap step.)
//! Whenever you exert a creature, tap target creature an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfTheTrue
    .abilities(&[
        Ability::exert(None),
        Ability::triggered(&Trigger::exerts(Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::Tap(target())),
    ])
    .card();
