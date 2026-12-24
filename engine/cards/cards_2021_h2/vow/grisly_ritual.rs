// Generated from the card store by `just card header`: notes go below the end marker.
//! Grisly Ritual {5}{B}
//! Sorcery
//!
//! Destroy target creature or planeswalker. Create two Blood tokens. (They're artifacts with "{1},
//! {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread fd2da86fdd8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::GrislyRitual
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &BLOOD, 2),
        ]))])
    .card()
    .creating(&[&BLOOD]);
