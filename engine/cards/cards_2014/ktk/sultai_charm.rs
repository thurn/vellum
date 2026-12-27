// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Charm {B}{G}{U}
//! Instant
//!
//! Choose one —
//! • Destroy target monocolored creature.
//! • Destroy target artifact or enchantment.
//! • Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::ColorCount(1),
            ]))],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::ENCHANTMENT),
            ))],
        ),
        Mode::new(&sequence(&[draw(you(), 2), discard(you(), 1)]), &[]),
    ]))])
    .card();
