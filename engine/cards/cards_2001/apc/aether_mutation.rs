// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Mutation {3}{G}{U}
//! Sorcery
//!
//! Return target creature to its owner's hand. Create X 1/1 green Saproling creature tokens, where
//! X is that creature's mana value.
// End of the generated card header.
// Provisional (unread deb4314f5caf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aether Mutation
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::AetherMutation
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::ManaValue(target()),
                Arrival::NONE,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card()
    .creating(&[&SAPROLING]);
