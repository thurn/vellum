// Generated from the card store by `just card header`: notes go below the end marker.
//! Archmage's Charm {U}{U}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell.
//! • Target player draws two cards.
//! • Gain control of target nonland permanent with mana value 1 or less.
// End of the generated card header.
// Provisional (unread 63ed97a8918f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchmagesCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&counter(target()), &[TargetSpec::spell()]),
        Mode::new(&draw(target_player(), 2), &[TargetSpec::player()]),
        Mode::new(
            &modify(target(), &[Modification::Control], Duration::Indefinite),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    mana_value_at_most(1),
                ]),
            )],
        ),
    ]))])
    .card();
