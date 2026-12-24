// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Ascension {1}{W}
//! Instant
//!
//! Exile target creature or planeswalker. Its controller creates a 4/4 white Angel creature token
//! with flying.
// End of the generated card header.
// Provisional (unread a605c2e3763b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Angelic Ascension
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AngelicAscension
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(controller_of(nth_target(0)), &ANGEL, 1),
        ]))])
    .card()
    .creating(&[&ANGEL]);
