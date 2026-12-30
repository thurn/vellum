// Generated from the card store by `just card header`: notes go below the end marker.
//! Snowfall {2}{U}
//! Enchantment
//!
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Whenever an Island is tapped for mana, its controller may add an additional {U}. If that Island
//! is snow, its controller may add an additional {U}{U} instead. Spend this mana only to pay
//! cumulative upkeep costs.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Snowfall
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{U}"))),
        Ability::mana_change(&ManaChange::MayAddRestricted {
            tapped: Filter::Subtype(Subtype::Island),
            added: ManaSet::one(ManaColor::Blue),
            instead: Some((
                Filter::Supertypes(Supertypes::SNOW),
                ManaSet::of(ManaColor::Blue, 2),
            )),
            spend: &ManaRestriction::CUMULATIVE_UPKEEP,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNOWFALL: &str = Card::Snowfall;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("One Island pays for two counters")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(SNOWFALL).counters(CounterKind::Age, 1),
                    Permanent::new(Card::Island),
                ],
            )
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(SNOWFALL, 1),
                ME.tapped(Card::Island, 1),
            ]),
        Scenario::new("A snow Island adds {U}{U} instead, so one pays for three counters")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(SNOWFALL).counters(CounterKind::Age, 2),
                    Permanent::new(Card::SnowCoveredIsland),
                ],
            )
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(SNOWFALL, 1),
            ]),
        Scenario::new("A snow Island does not pay for four counters")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(SNOWFALL).counters(CounterKind::Age, 3),
                    Permanent::new(Card::SnowCoveredIsland),
                ],
            )
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, SNOWFALL, 1),
            ]),
    ];
}
