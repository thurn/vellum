// Generated from the card store by `just card header`: notes go below the end marker.
//! Resculpt {1}{U}
//! Instant
//!
//! Exile target artifact or creature. Its controller creates a 4/4 blue and red Elemental creature
//! token.
// End of the generated card header.
// Provisional (unread 65f405ce145a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Resculpt
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::Resculpt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(controller_of(nth_target(0)), &ELEMENTAL, 1),
        ]))])
    .card()
    .creating(&[&ELEMENTAL]);
