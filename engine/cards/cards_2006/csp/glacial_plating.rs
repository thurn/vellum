// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Plating {2}{W}{W}
//! Snow Enchantment — Aura
//!
//! Enchant creature
//! Cumulative upkeep {S} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it. {S} can be paid
//! with one mana from a snow source.)
//! Enchanted creature gets +3/+3 for each age counter on this Aura.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialPlating
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::cumulative_upkeep(Cost::mana(mana("{S}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(3, &Amount::Counters(Objects::This, CounterKind::Age)),
                &Amount::Times(3, &Amount::Counters(Objects::This, CounterKind::Age)),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLATING: &str = Card::GlacialPlating;
    const SNOW: &str = Card::SnowCoveredPlains;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it is kept with snow mana, and each counter gives +3/+3")
                .at(1, P0, TurnStep::PostcombatMain)
                .hand(P0, &[PLATING])
                .battlefield(P0, &[Prop::Vanilla, SNOW, SNOW, SNOW, SNOW])
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.casts(PLATING),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.yes(),
                    ME.controls(PLATING, 1),
                    ME.tapped(SNOW, 1),
                    ME.counters(PLATING, CounterKind::Age, 1),
                    ME.pt(Prop::Vanilla, 5, 4),
                ]),
        ];
}
