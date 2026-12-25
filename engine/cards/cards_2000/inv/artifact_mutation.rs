// Generated from the card store by `just card header`: notes go below the end marker.
//! Artifact Mutation {R}{G}
//! Instant
//!
//! Destroy target artifact. It can't be regenerated. Create X 1/1 green Saproling creature tokens,
//! where X is that artifact's mana value.
// End of the generated card header.
// Provisional (unread 1a2a6926e794, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Artifact Mutation
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::ArtifactMutation
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::ManaValue(target()),
                Arrival::NONE,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Artifact)),
    ])])
    .card()
    .creating(&[&SAPROLING]);
