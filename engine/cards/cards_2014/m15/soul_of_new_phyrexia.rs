// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of New Phyrexia {6}
//! Artifact Creature — Phyrexian Avatar, 6/6
//!
//! Trample
//! {5}: Permanents you control gain indestructible until end of turn.
//! {5}, Exile this card from your graveyard: Permanents you control gain indestructible until end
//! of turn.
// End of the generated card header.
// Phase draft 915470329f07: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulOfNewPhyrexia
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}"))).effect(&modify(
            permanents(Filter::Whose(&Players::You)),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::This(CostAction::Exile)]))
            .in_graveyard()
            .effect(&modify(
                permanents(Filter::Whose(&Players::You)),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
