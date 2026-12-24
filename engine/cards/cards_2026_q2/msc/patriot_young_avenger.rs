// Generated from the card store by `just card header`: notes go below the end marker.
//! Patriot, Young Avenger {2}{R/W}
//! Legendary Creature — Human Hero, 3/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! As long as Patriot is equipped, other creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread 7f32fe0c046a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatriotYoungAvenger
    .abilities(&[
        Ability::prowess(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .card();
