// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleeful Demolition {R}
//! Sorcery
//!
//! Destroy target artifact. If you controlled that artifact, create three 1/1 red Phyrexian Goblin
//! creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gleeful Demolition
static PHYREXIAN_GOBLIN: CardDef = Token::PhyrexianGoblinToken.card();

pub static CARD: CardDef = Printed::GleefulDemolition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::WasControlledBy(target(), &Players::You),
                &create_tokens(you(), &PHYREXIAN_GOBLIN, 3),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Artifact))])])
    .card()
    .creating(&[&PHYREXIAN_GOBLIN]);
