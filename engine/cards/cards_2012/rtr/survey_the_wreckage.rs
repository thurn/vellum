// Generated from the card store by `just card header`: notes go below the end marker.
//! Survey the Wreckage {4}{R}
//! Sorcery
//!
//! Destroy target land. Create a 1/1 red Goblin creature token.
// End of the generated card header.
// Phase draft 221ad33df4aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Survey the Wreckage
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SurveyTheWreckage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &GOBLIN, 1),
        ]))])
    .card()
    .creating(&[&GOBLIN]);
