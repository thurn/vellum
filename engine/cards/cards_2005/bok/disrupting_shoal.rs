// Generated from the card store by `just card header`: notes go below the end marker.
//! Disrupting Shoal {X}{U}{U}
//! Instant — Arcane
//!
//! You may exile a blue card with mana value X from your hand rather than pay this spell's mana
//! cost.
//! Counter target spell if its mana value is X.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptingShoal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Compare(Amount::ManaValue(target()), Comparison::Equal, Amount::X),
            &counter(target()),
        ))
        .x_from_cost()])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::All(&[Filter::Colors(Colors::BLUE), mana_value_is_x()]),
        )],
    }])
    .card();
