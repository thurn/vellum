// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherbloom Charm {B}{G}
//! Instant
//!
//! Choose one —
//! • You may sacrifice a permanent. If you do, draw two cards.
//! • You gain 5 life.
//! • Destroy target nonland permanent with mana value 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherbloomCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                may(you(), &sacrifice_chosen(you(), Filter::Any, 1)),
                if_then(if_you_do(), &draw(you(), 2)),
            ]),
            &[],
        ),
        Mode::new(&gain_life(you(), 5), &[]),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                nonland(),
                mana_value_at_most(2),
            ]))],
        ),
    ]))])
    .card();
