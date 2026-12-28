// Generated from the card store by `just card header`: notes go below the end marker.
//! Thelon of Havenwood {G}{G}
//! Legendary Creature — Elf Druid, 2/2
//!
//! Each Fungus creature gets +1/+1 for each spore counter on it.
//! {B}{G}, Exile a Fungus card from a graveyard: Put a spore counter on each Fungus on the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPORE_COUNTERS: Amount = Amount::Counters(those(), CounterKind::Spore);

pub static CARD: CardDef = Printed::ThelonOfHavenwood
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Subtype(Subtype::Fungus)])),
            condition: None,
            modifications: &[Modification::plus_pt_by(&SPORE_COUNTERS, &SPORE_COUNTERS)],
        }),
        Ability::activated(Cost::of(
            mana("{B}{G}"),
            &[CostPart::exile_from_any_graveyard(Filter::Subtype(
                Subtype::Fungus,
            ))],
        ))
        .effect(&add_counters(
            permanents(Filter::Subtype(Subtype::Fungus)),
            CounterKind::Spore,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
