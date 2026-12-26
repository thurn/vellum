// Generated from the card store by `just card header`: notes go below the end marker.
//! World Shaper {3}{G}
//! Creature — Merfolk Shaman, 3/3
//!
//! Whenever this creature attacks, you may mill three cards.
//! When this creature dies, return all land cards from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::WorldShaper
    .abilities(&[
        whenever_attacks(&may(you(), &mill(you(), 3))),
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Types(Types::LAND),
            ))
        })),
    ])
    .card();
