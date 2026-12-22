// Generated from the card store by `just card header`: notes go below the end marker.
//! Hua Tuo, Honored Physician {1}{G}{G}
//! Legendary Creature — Human, 1/2
//!
//! {T}: Put target creature card from your graveyard on top of your library. Activate only during
//! your turn, before attackers are declared.
// End of the generated card header.
// Phase draft dd80c976a6df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuaTuoHonoredPhysician
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
