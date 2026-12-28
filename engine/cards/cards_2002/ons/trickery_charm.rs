// Generated from the card store by `just card header`: notes go below the end marker.
//! Trickery Charm {U}
//! Instant
//!
//! Choose one —
//! • Target creature gains flying until end of turn.
//! • Target creature becomes the creature type of your choice until end of turn.
//! • Look at the top four cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrickeryCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::CreatureType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(&reorder_top(you(), 4), &[]),
    ]))])
    .card();
