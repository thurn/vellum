// Generated from the card store by `just card header`: notes go below the end marker.
//! Katilda, Dawnhart Prime {G}{W}
//! Legendary Creature — Human Warlock, 1/1
//!
//! Protection from Werewolves
//! Human creatures you control have "{T}: Add one mana of any of this creature's colors."
//! {4}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::KatildaDawnhartPrime
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Werewolf),
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(mana("{4}{G}{W}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .grants(&[Ability::mana_of(Cost::TAP, &[Term::colors_of_this()])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
