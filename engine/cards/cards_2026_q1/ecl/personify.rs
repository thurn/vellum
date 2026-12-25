// Generated from the card store by `just card header`: notes go below the end marker.
//! Personify {1}{W}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control. Create a 1/1 colorless Shapeshifter creature token with changeling. (It's every
//! creature type.)
// End of the generated card header.
// Provisional (unread f3525635aace, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Personify
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::Personify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            create_tokens(you(), &SHAPESHIFTER, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card()
    .creating(&[&SHAPESHIFTER]);
