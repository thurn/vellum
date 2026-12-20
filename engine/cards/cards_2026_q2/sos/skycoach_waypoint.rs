// Generated from the card store by `just card header`: notes go below the end marker.
//! Skycoach Waypoint
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}: Target creature becomes prepared. (Only creatures with prepare spells can become
//! prepared.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkycoachWaypoint
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(ManaCost::generic(3), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::SetPrepared {
                objects: target(),
                prepared: true,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAYPOINT: &str = Card::SkycoachWaypoint;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Skycoach Waypoint pays for an artifact")
            .battlefield(P0, &[WAYPOINT])
            .hand(P0, &[Prop::Equipment])
            .actions(&[
                ME.casts(Prop::Equipment),
                ME.tapped(WAYPOINT, 1),
                Resolve,
                ME.controls(Prop::Equipment, 1),
            ]),
        Scenario::new("Skycoach Waypoint prepares a second Have a Bite after the first is cast")
            .interaction(&[Card::AdventurousEaterHaveABite])
            .battlefield(P0, &[SWAMP; 7])
            .hand(P0, &[Card::AdventurousEaterHaveABite, WAYPOINT])
            .actions(&[
                ME.casts("Adventurous Eater"),
                Resolve,
                ME.casts_face("Have a Bite", FaceIx::BACK),
                Resolve,
                ME.has(Zone::Exile, "Have a Bite", 0),
                ME.plays(WAYPOINT),
                ME.activates(WAYPOINT, 1),
                ME.tapped(WAYPOINT, 1),
                ME.tapped(SWAMP, 7),
                Resolve,
                ME.has(Zone::Exile, "Have a Bite", 1),
            ]),
    ];
}
