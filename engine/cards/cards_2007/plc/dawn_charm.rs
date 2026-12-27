// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn Charm {1}{W}
//! Instant
//!
//! Choose one —
//! • Prevent all combat damage that would be dealt this turn.
//! • Regenerate target creature.
//! • Counter target spell that targets you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &prevent_damage(
                Recipients::Both(
                    Players::EachPlayer,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Any,
                    },
                ),
                Prevention::All,
                None,
                PreventSide::To,
                true,
            ),
            &[],
        ),
        Mode::new(&regenerate(target()), &[TargetSpec::creature()]),
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Targets {
                    what: &Recipients::Players(Players::You),
                    only: false,
                },
            )],
        ),
    ]))])
    .card();
