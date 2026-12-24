// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrosive Gale {X}{G/P}
//! Sorcery
//!
//! ({G/P} can be paid with either {G} or 2 life.)
//! Corrosive Gale deals X damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 27b5c34b682c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorrosiveGale
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::X,
    })])
    .card();
