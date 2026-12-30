// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedling Charm {G}
//! Instant
//!
//! Choose one —
//! • Return target Aura attached to a creature to its owner's hand.
//! • Regenerate target green creature.
//! • Target creature gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedlingCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
            ]))],
        ),
        Mode::new(
            &regenerate(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            )],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
