// Generated from the card store by `just card header`: notes go below the end marker.
//! Embereth Shieldbreaker {1}{R}
//! Creature — Human Knight, 2/1
//!
//! Battle Display {R}
//! Sorcery — Adventure
//!
//! Destroy target artifact. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Phase draft 509a84bf3823: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EmberethShieldbreaker,
    PrintedShape::EmberethShieldbreaker,
    &[
        Printed::EmberethShieldbreaker,
        Printed::BattleDisplay.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target()))]),
    ],
);
