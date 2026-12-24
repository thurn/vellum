// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Augur {3}{U}
//! Creature — Bird Wizard, 2/2
//!
//! Flying
//! Sacrifice this creature: Return up to two target creatures to their owners' hands. Activate only
//! during your upkeep.
// End of the generated card header.
// Phase draft 3b015de8877d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenAugur
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
