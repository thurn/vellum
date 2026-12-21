// Generated from the card store by `just card header`: notes go below the end marker.
//! Transplant Theorist {3}{U}
//! Artifact Creature — Phyrexian Artificer, 2/4
//!
//! Whenever this creature or another artifact you control enters, you may draw a card. If you do,
//! discard a card.
//! {2}: Put target card from your graveyard on the bottom of your library.
// End of the generated card header.
// Phase draft 72af99ce794e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TransplantTheorist
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
