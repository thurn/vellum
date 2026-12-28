// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnashing of Teeth {1}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it
//! instead.
//! • Creatures target player controls get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GnashingOfTeeth
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(-5, -5)],
                    Duration::EndOfTurn,
                ),
                exile_instead_if_dies_this_turn(target()),
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                permanents_controlled_by(&Players::Target(SpecIx::new(0)), creature()),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
