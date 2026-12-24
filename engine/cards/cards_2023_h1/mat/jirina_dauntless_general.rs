// Generated from the card store by `just card header`: notes go below the end marker.
//! Jirina, Dauntless General {W}{B}
//! Legendary Creature — Human Soldier, 2/2
//!
//! When Jirina enters, exile target player's graveyard.
//! Sacrifice Jirina: Humans you control gain hexproof and indestructible until end of turn.
// End of the generated card header.
// Phase draft e50ef84716d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JirinaDauntlessGeneral
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&exile(graveyard_of(&target_player()))),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Human),
            ])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
