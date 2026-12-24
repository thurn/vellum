// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Resistance {1}{G}
//! Instant
//!
//! Escalate {G} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Target creature gains hexproof and indestructible until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveResistance
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
                ),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::AddKeywords(
                            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                        )],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
            ],
        )
        .escalating(mana("{G}")),
    )])
    .card();
