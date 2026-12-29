// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom, Deadly Devourer {2}{B}{G}
//! Legendary Creature — Symbiote Villain, 4/4
//!
//! Vigilance, menace
//! {3}: Exile target creature card from a graveyard. When you do, put X +1/+1 counters on target
//! Symbiote, where X is the exiled card's toughness.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomDeadlyDevourer
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::graveyard_card(creature()))
            .effect(&sequence(&[
                exile(target()),
                reflexive_carrying(if_you_do(), 1, &Amount::Toughness(Objects::ExiledThisWay)),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::Subtype(Subtype::Symbiote)))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
