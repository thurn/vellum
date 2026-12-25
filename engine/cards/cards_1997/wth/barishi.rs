// Generated from the card store by `just card header`: notes go below the end marker.
//! Barishi {2}{G}{G}
//! Creature — Elemental, 4/3
//!
//! When this creature dies, exile it, then shuffle all creature cards from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (unread f24d51593a3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Barishi
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            shuffle_into(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
            ),
        ]))])
    .card();
