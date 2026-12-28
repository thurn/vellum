// Generated from the card store by `just card header`: notes go below the end marker.
//! Impossible Choice {2}{B}
//! Instant
//!
//! Choose one —
//! • Surgical Separation — Destroy target creature. Its controller creates two 1/1 red Officer
//! creature tokens.
//! • Remain Fused — You draw two cards and each player loses 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::ImpossibleChoice
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                destroy(target()),
                create_tokens(its_controller(), &OFFICER, 2),
            ]),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Surgical Separation")),
        Mode::new(
            &sequence(&[draw(you(), 2), lose_life(each_player(), 2)]),
            &[],
        )
        .costed(ManaCost::NONE, Some("Remain Fused")),
    ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&OFFICER]);
