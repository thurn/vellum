// Generated from the card store by `just card header`: notes go below the end marker.
//! Bovine Intervention {1}{W}
//! Instant
//!
//! Destroy target artifact or creature. Its controller creates a 2/2 white Ox creature token.
// End of the generated card header.
// Provisional (unread ef3a2be497c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bovine Intervention
static OX: CardDef = Token::OxToken.card();

pub static CARD: CardDef = Printed::BovineIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &OX, 1),
        ]))])
    .card()
    .creating(&[&OX]);
