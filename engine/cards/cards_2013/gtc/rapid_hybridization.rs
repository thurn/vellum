// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapid Hybridization {U}
//! Instant
//!
//! Destroy target creature. It can't be regenerated. That creature's controller creates a 3/3 green
//! Frog Lizard creature token.
// End of the generated card header.
// Provisional (unread 11d63be9940f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rapid Hybridization
static FROG_LIZARD: CardDef = Token::FrogLizardToken.card();

pub static CARD: CardDef = Printed::RapidHybridization
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            create_tokens(controller_of(nth_target(0)), &FROG_LIZARD, 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card()
    .creating(&[&FROG_LIZARD]);
