// Generated from the card store by `just card header`: notes go below the end marker.
//! Edward Kenway {2}{U}{B}{R}
//! Legendary Creature — Human Assassin Pirate, 5/5
//!
//! At the beginning of your end step, create a Treasure token for each tapped Assassin, Pirate,
//! and/or Vehicle you control.
//! Whenever a Vehicle you control deals combat damage to a player, look at the top card of that
//! player's library, then exile it face down. You may play that card for as long as it remains
//! exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

const TAPPED_CREW: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Assassin),
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Vehicle),
    ]),
    Filter::Tapped,
    yours(),
])));

pub static CARD: CardDef = Printed::EdwardKenway
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(you(), &TREASURE, TAPPED_CREW, Arrival::NONE),
        ),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            dig_face_down(you(), &Players::ThatPlayer, 1, 1),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
