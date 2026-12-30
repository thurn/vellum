// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Crawler {4}
//! Artifact Creature — Construct, 1/1
//!
//! Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.
//! Remove a +1/+1 counter from this creature: Add one mana of any color.
//! {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineCrawler
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ColorsSpent),
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
