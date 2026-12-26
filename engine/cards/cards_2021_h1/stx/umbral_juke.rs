// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbral Juke {2}{B}
//! Instant
//!
//! Choose one —
//! • Target player sacrifices a creature or planeswalker of their choice.
//! • Create a 2/1 white and black Inkling creature token with flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::UmbralJuke
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sacrifice_chosen(
                target_player(),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                1,
            ),
            &[TargetSpec::player()],
        ),
        Mode::new(&create_tokens(you(), &INKLING, 1), &[]),
    ]))])
    .card()
    .creating(&[&INKLING]);
