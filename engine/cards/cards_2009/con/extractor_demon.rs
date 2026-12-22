// Generated from the card store by `just card header`: notes go below the end marker.
//! Extractor Demon {4}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! Whenever another creature leaves the battlefield, you may have target player mill two cards.
//! Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 0d074e804423: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtractorDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .target(&TargetSpec::player())
        .effect(&may(you(), &mill(target_player(), 2))),
        Ability::unearth(mana("{2}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
