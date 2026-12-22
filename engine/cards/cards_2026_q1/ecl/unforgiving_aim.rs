// Generated from the card store by `just card header`: notes go below the end marker.
//! Unforgiving Aim {2}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with flying.
//! • Destroy target enchantment.
//! • Create a 2/2 black and green Elf creature token.
// End of the generated card header.
// Phase draft df4c371924c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Unforgiving Aim
static ELF: CardDef = Token::ElfToken.card();

pub static CARD: CardDef = Printed::UnforgivingAim
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FLYING),
                    ]),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
            Mode::new(&create_tokens(you(), &ELF, 1), &[]),
        ],
        spree: false,
    })])
    .card()
    .creating(&[&ELF]);
