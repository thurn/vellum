// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast or Famine {3}{B}
//! Instant
//!
//! Choose one —
//! • Create a 2/2 black Zombie creature token.
//! • Destroy target nonartifact, nonblack creature. It can't be regenerated.
// End of the generated card header.
// Phase draft e92d2b18386a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Feast or Famine
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::FeastOrFamine
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&create_tokens(you(), &ZOMBIE, 1), &[]),
            Mode::new(
                &destroy_without_regeneration(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Types(Types::ARTIFACT)),
                        Filter::Not(&Filter::Colors(Colors::BLACK)),
                    ]),
                )],
            ),
        ],
        spree: false,
    })])
    .card()
    .creating(&[&ZOMBIE]);
