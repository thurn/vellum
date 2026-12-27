// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine of the Forsaken Gods
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {C}{C}. Spend this mana only to cast colorless spells. Activate only if you control
//! seven or more lands.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrineOfTheForsakenGods
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))
            .spent_only(&ManaRestriction {
                cast: Filter::Colorless,
                from: ZoneSet::ALL,
                also: AlsoPays::Nothing,
                rider: None,
            })
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Shrine of the Forsaken Gods taps for {C}{C} for a colorless spell with seven lands",
    )
    .interaction(&[Card::MindStone])
    .hand(P0, &[Card::MindStone])
    .battlefield(P0, &[Card::ShrineOfTheForsakenGods])
    .permanents(
        P0,
        &[
            Permanent::new(Card::Forest).tapped(),
            Permanent::new(Card::Forest).tapped(),
            Permanent::new(Card::Forest).tapped(),
            Permanent::new(Card::Forest).tapped(),
            Permanent::new(Card::Forest).tapped(),
            Permanent::new(Card::Forest).tapped(),
        ],
    )
    .actions(&[
        ME.casts(Card::MindStone),
        Resolve,
        ME.controls(Card::MindStone, 1),
        ME.tapped(Card::ShrineOfTheForsakenGods, 1),
    ])];
}
