// Generated from the card store by `just card header`: notes go below the end marker.
//! Xiahou Dun, the One-Eyed {2}{B}{B}
//! Legendary Creature — Human Soldier, 3/2
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Sacrifice Xiahou Dun: Return target black card from your graveyard to your hand. Activate only
//! during your turn, before attackers are declared.
// End of the generated card header.
// Phase draft 606d8789458e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XiahouDunTheOneEyed
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::BLACK)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
