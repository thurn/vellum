// Generated from the card store by `just card header`: notes go below the end marker.
//! Clamavus {4}{G}
//! Creature — Human Tyranid Artificer, 3/3
//!
//! Proclamator Hailer — Each creature you control gets +1/+1 for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each +1/+1 counter on it": on the creature that gets the bonus.
static ITS_COUNTERS: Amount = Amount::Counters(Objects::Those, CounterKind::PlusOne);

pub static CARD: CardDef = Printed::Clamavus
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &[Modification::plus_pt_by(&ITS_COUNTERS, &ITS_COUNTERS)],
    })])
    .wordings(&[Wording::of(0).says_each()])
    .flavor_words(&[FlavorWord::new(0, "Proclamator Hailer")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLAMAVUS: &str = Card::Clamavus;
    const BEARS: &str = Prop::GreenCreature;
    const GIANT: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // Each creature reads its own counters, and an opponent's creature gets nothing.
        Scenario::new("Clamavus gives each of its controller's creatures a bonus for its counters")
            .permanents(
                P0,
                &[
                    Permanent::new(CLAMAVUS),
                    Permanent::new(BEARS).counters(CounterKind::PlusOne, 2),
                    Permanent::new(GIANT).counters(CounterKind::PlusOne, 1),
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.pt(CLAMAVUS, 3, 3),
                ME.pt(BEARS, 6, 6),
                THEM.pt(BEARS, 3, 3),
            ]),
    ];
}
