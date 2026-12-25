// Generated from the card store by `just card header`: notes go below the end marker.
//! Adriana, Captain of the Guard {3}{R}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Other creatures you control have melee. (If a creature has multiple instances of melee, each
//! triggers separately.)
// End of the generated card header.
// Provisional (unread 7ee078b3314a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdrianaCaptainOfTheGuard
    .abilities(&[
        Ability::MELEE,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::MELEE])
    .card();
