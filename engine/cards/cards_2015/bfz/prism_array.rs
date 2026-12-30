// Generated from the card store by `just card header`: notes go below the end marker.
//! Prism Array {4}{U}
//! Enchantment
//!
//! Converge — This enchantment enters with a crystal counter on it for each color of mana spent to
//! cast it.
//! Remove a crystal counter from this enchantment: Tap target creature.
//! {W}{U}{B}{R}{G}: Scry 3.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismArray
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Crystal,
            &Amount::Paid(PaidAmount::ColorsSpent),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Crystal)]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&scry(you(), 3)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
