// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Passage {2}{G}
//! Enchantment
//!
//! Whenever a creature you control is dealt damage, put a +1/+1 counter on it. (It must survive the
//! damage to get the counter.)
// End of the generated card header.
// Provisional (unread 52125fe39e23, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfPassage
    .abilities(&[Ability::triggered(&Trigger::is_dealt_damage(
        vellum_card::Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        false,
    ))
    .effect(&add_counters(that_card(), CounterKind::PlusOne, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
