// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Extruder {1}{R}
//! Artifact
//!
//! When this artifact enters, it deals 2 damage to any target.
//! {2}, {T}, Sacrifice another artifact: Create a 3/3 colorless Golem artifact creature token.
// End of the generated card header.
// Phase draft 85ee5d222dda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Legion Extruder
static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = Printed::LegionExtruder
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&create_tokens(you(), &GOLEM, 1)),
    ])
    .card()
    .creating(&[&GOLEM]);
