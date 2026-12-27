// Generated from the card store by `just card header`: notes go below the end marker.
//! Preeminent Captain {2}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Whenever this creature attacks, you may put a Soldier creature card from your hand onto the
//! battlefield tapped and attacking.
// End of the generated card header.
// Provisional (unread 865024fa6e0b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

pub static CARD: CardDef = Printed::PreeminentCaptain
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[whenever_attacks(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Soldier),
                ]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            tapped: true,
            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
            ..onto_battlefield(those())
        }),
    ]))])
    .card();
