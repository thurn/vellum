// Generated from the card store by `just card header`: notes go below the end marker.
//! Vilis, Broker of Blood {5}{B}{B}{B}
//! Legendary Creature — Demon, 8/8
//!
//! Flying
//! {B}, Pay 2 life: Target creature gets -1/-1 until end of turn.
//! Whenever you lose life, draw that many cards. (Damage causes loss of life.)
// End of the generated card header.
// Phase draft a064b058c95c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VilisBrokerOfBlood
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(2)]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&const { Trigger::loses_life(Players::You) }).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();
