// Generated from the card store by `just card header`: notes go below the end marker.
//! Pursuit of Knowledge {3}{W}
//! Enchantment
//!
//! If you would draw a card, you may put a study counter on this enchantment instead.
//! Remove three study counters from this enchantment, Sacrifice this enchantment: Draw seven cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PursuitOfKnowledge
        .abilities(&[
            Ability::replacing(&Replacement::may_replace_draws(Players::You))
                .effect(&add_counters(this(), CounterKind::Study, 1)),
            Ability::activated(Cost::of_parts(&[
                CostPart::remove_n(CounterKind::Study, 3),
                CostPart::SACRIFICE,
            ]))
            .effect(&draw(you(), 7)),
        ])
        .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
        .card();
