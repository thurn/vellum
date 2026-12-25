// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania, Proud Pummeler {3}{R}
//! Legendary Creature — Human Villain, 3/3
//!
//! First strike
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Other creatures you control have melee.
// End of the generated card header.
// Provisional (unread 82e3fc9b3729, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniaProudPummeler
    .keywords(Keywords::FIRST_STRIKE)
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
