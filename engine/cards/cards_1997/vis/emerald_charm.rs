// Generated from the card store by `just card header`: notes go below the end marker.
//! Emerald Charm {G}
//! Instant
//!
//! Choose one —
//! • Untap target permanent.
//! • Destroy target non-Aura enchantment.
//! • Target creature loses flying until end of turn.
// End of the generated card header.
// Phase draft 9a2b6faa08b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmeraldCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::Untap(target()),
                &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    ]),
                )],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::LoseKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
