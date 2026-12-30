// Generated from the card store by `just card header`: notes go below the end marker.
//! Last-Ditch Effort {R}
//! Instant
//!
//! Sacrifice any number of creatures. Last-Ditch Effort deals that much damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LastDitchEffort
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            sequence(&[
                choose_any_number(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Sacrifice),
                ),
                sacrifice(those()),
            ]),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
