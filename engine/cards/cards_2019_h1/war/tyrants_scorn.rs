// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant's Scorn {U}{B}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with mana value 3 or less.
//! • Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread dedc276ccd14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantsScorn
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
            )],
        ),
        Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
    ]))])
    .card();
