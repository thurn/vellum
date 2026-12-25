// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Mutation {G}{W}
//! Instant
//!
//! Destroy target enchantment. Create X 1/1 green Saproling creature tokens, where X is that
//! enchantment's mana value.
// End of the generated card header.
// Provisional (unread f5b7bc97c281, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aura Mutation
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::AuraMutation
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::ManaValue(target()),
                Arrival::NONE,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Enchantment))])])
    .card()
    .creating(&[&SAPROLING]);
