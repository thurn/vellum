// Generated from the card store by `just card header`: notes go below the end marker.
//! Treva's Charm {G}{W}{U}
//! Instant
//!
//! Choose one —
//! • Destroy target enchantment.
//! • Exile target attacking creature.
//! • Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 08d2b5a5c530, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrevasCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )],
        ),
        Mode::new(&sequence(&[draw(you(), 1), discard(you(), 1)]), &[]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
