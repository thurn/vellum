// Generated from the card store by `just card header`: notes go below the end marker.
//! Chthonian Nightmare {1}{B}
//! Enchantment
//!
//! When this enchantment enters, you get {E}{E}{E} (three energy counters).
//! Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return target
//! creature card with mana value X from your graveyard to the battlefield. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChthonianNightmare
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[
            CostPart::PayCountersX(CounterKind::Energy),
            CostPart::sacrifice(creature()),
            CostPart::RETURN_THIS,
        ]))
        .as_a_sorcery()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
            mana_value_is_x(),
        ])))
        .effect(&return_to_battlefield(target())),
    ])
    .card();
