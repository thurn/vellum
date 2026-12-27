// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Charm {U}{B}
//! Instant
//!
//! Choose one —
//! • Counter target sorcery spell.
//! • Destroy target creature with power 2 or less.
//! • Look at the top three cards of target player's library. Put one back and the rest into that
//! player's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DimirCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::SORCERY),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                power_at_most(2),
            ]))],
        ),
        Mode::new(
            &Effect::Dig {
                player: you(),
                library: Some(&Players::Target(SpecIx::new(0))),
                look: Amount::Fixed(3),
                take: Taken::None,
                top: 1,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            },
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
