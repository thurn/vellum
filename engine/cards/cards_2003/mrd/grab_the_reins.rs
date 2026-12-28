// Generated from the card store by `just card header`: notes go below the end marker.
//! Grab the Reins {3}{R}
//! Instant
//!
//! Choose one —
//! • Until end of turn, you gain control of target creature and it gains haste.
//! • Sacrifice a creature. Grab the Reins deals damage equal to that creature's power to any
//! target.
//! Entwine {2}{R} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GrabTheReins
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &sequence(&[
                sacrifice_chosen(you(), creature(), 1),
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Power(sacrificed()),
                },
            ]),
            &[TargetSpec::any_target()],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
