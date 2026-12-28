// Generated from the card store by `just card header`: notes go below the end marker.
//! Quinjet Technician {1}{R}
//! Creature — Human Artificer, 2/1
//!
//! {T}: Add {R}.
//! {T}: Add {R}{R}. Spend this mana only to activate power-up abilities.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to activate power-up abilities."
const POWER_UPS: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::PowerUp,
    rider: None,
};

pub static CARD: CardDef = Printed::QuinjetTechnician
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 2)).spent_only(&POWER_UPS),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TECHNICIAN: &str = Card::QuinjetTechnician;
    const VILLAIN: &str = Card::VolcanicVillain;
    const BASHTRONAUT: &str = Card::BurnoutBashtronaut;
    const CORALSMITH: &str = Card::MerfolkCoralsmith;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // {5}{R}, less the {2}{R} of a creature that entered this turn: {3}, two of it from the
        // Technician.
        Scenario::new("Quinjet Technician pays {R}{R} of a power-up ability")
            .interaction(&[VILLAIN])
            .battlefield(P0, &[TECHNICIAN, VILLAIN, MOUNTAIN])
            .actions(&[
                ME.activates(VILLAIN, 0),
                Resolve,
                ME.counters(VILLAIN, CounterKind::PlusOne, 2),
                ME.tapped(TECHNICIAN, 1),
                ME.tapped(MOUNTAIN, 1),
            ]),
        // The Technician's {R} pays the {1} of Merfolk Coralsmith's ability, and its {R}{R} does
        // not pay the {2} of Burnout Bashtronaut's.
        Scenario::new("Quinjet Technician pays only {R} of another ability")
            .interaction(&[BASHTRONAUT, CORALSMITH])
            .battlefield(P0, &[TECHNICIAN, BASHTRONAUT, CORALSMITH])
            .actions(&[
                ME.can_activate(CORALSMITH, true),
                ME.can_activate(BASHTRONAUT, false),
            ]),
    ];
}
