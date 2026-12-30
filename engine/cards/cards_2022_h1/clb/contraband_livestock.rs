// Generated from the card store by `just card header`: notes go below the end marker.
//! Contraband Livestock {1}{W}
//! Instant
//!
//! Exile target creature, then roll a d20.
//! 1—9 | Its controller creates a 4/4 green Ox creature token.
//! 10—19 | Its controller creates a 2/2 green Boar creature token.
//! 20 | Its controller creates a 0/1 white Goat creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OX: CardDef = Token::OxToken.card();
static BOAR: CardDef = Token::BoarToken.card();
static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::ContrabandLivestock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            Effect::roll_d(
                20,
                &[
                    row(1, 9, &[create_tokens(controller_of(nth_target(0)), &OX, 1)]),
                    row(
                        10,
                        19,
                        &[create_tokens(controller_of(nth_target(0)), &BOAR, 1)],
                    ),
                    row(
                        20,
                        20,
                        &[create_tokens(controller_of(nth_target(0)), &GOAT, 1)],
                    ),
                ],
            ),
        ]))])
    .card()
    .creating(&[&OX, &BOAR, &GOAT]);
