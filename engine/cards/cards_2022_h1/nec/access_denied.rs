// Generated from the card store by `just card header`: notes go below the end marker.
//! Access Denied {3}{U}{U}
//! Instant
//!
//! Counter target spell. Create X 1/1 colorless Thopter artifact creature tokens with flying, where
//! X is that spell's mana value.
// End of the generated card header.
// Provisional (unread 97ad5becdf5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Access Denied
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AccessDenied
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            create_tokens_arriving(you(), &THOPTER, Amount::ManaValue(target()), Arrival::NONE),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card()
    .creating(&[&THOPTER]);
