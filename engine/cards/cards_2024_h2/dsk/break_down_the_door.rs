// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Down the Door {2}{G}
//! Instant
//!
//! Choose one —
//! • Exile target artifact.
//! • Exile target enchantment.
//! • Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face
//! down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana
//! cost if it's a creature card.)
// End of the generated card header.
// Provisional (unread dd44df8fb155, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakDownTheDoor
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &exile(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
        Mode::new(&manifest_dread(you()), &[]),
    ]))])
    .card();
