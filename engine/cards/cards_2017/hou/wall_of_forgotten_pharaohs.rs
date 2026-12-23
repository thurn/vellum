// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Forgotten Pharaohs {2}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {T}: This creature deals 1 damage to target player or planeswalker. Activate only if you control
//! a Desert or there is a Desert card in your graveyard.
// End of the generated card header.
// Phase draft fdcc1c922bb7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfForgottenPharaohs
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Any(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Desert),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Desert),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
