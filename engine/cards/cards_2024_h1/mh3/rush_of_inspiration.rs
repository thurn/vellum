// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Inspiration {1}{U/R}{U/R}
//! Instant
//!
//! Draw two cards. Then discard a card at random unless you pay {E}{E} (two energy counters).
//!
//! Crackling Falls
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RushOfInspiration,
    PrintedShape::RushOfInspiration,
    &[
        Printed::RushOfInspiration.abilities(&[Ability::spell().effect(&sequence(&[
            draw(you(), 2),
            unless(
                &discard_at_random(you(), Amount::Fixed(1)),
                you(),
                Cost::part(&CostPart::PayCounters(CounterKind::Energy, 2)),
            ),
        ]))]),
        Printed::CracklingFalls.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
