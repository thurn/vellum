// Generated from the card store by `just card header`: notes go below the end marker.
//! Jirina, Dauntless General {W}{B}
//! Legendary Creature — Human Soldier, 2/2
//!
//! When Jirina enters, exile target player's graveyard.
//! Sacrifice Jirina: Humans you control gain hexproof and indestructible until end of turn.
// End of the generated card header.
// Provisional (unread e50ef84716d3, rulings, ui): `just set debt` says what is left to settle.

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
