// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Mutation {6}{B}{G}
//! Sorcery
//!
//! Destroy target nonblack creature. It can't be regenerated. Create X 1/1 green Saproling creature
//! tokens, where X is that creature's mana value.
// End of the generated card header.
// Provisional (unread 77a1de4365c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Death Mutation
use vellum_card::SpecIx;
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::DeathMutation
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::ManaValue(Objects::Target(SpecIx::new(0))),
                Arrival::NONE,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card()
    .creating(&[&SAPROLING]);
