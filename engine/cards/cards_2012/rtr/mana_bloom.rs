// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Bloom {X}{G}
//! Enchantment
//!
//! This enchantment enters with X charge counters on it.
//! Remove a charge counter from this enchantment: Add one mana of any color. Activate only once
//! each turn.
//! At the beginning of your upkeep, if this enchantment has no charge counters on it, return it to
//! its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaBloom
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::X,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        )
        .once_each_turn(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(this(), CounterKind::Charge),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
