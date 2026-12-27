// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Crossroads
//! Land
//!
//! {T}: Add {C}. ({C} represents colorless mana.)
//! {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a spell with devoid.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEVOID: ManaRestriction = ManaRestriction {
    cast: Filter::Keywords(Keywords::DEVOID),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::CorruptedCrossroads
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::any_color(1),
        )
        .spent_only(&DEVOID),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROSSROADS: &str = Card::CorruptedCrossroads;

    pub const SCENARIOS: &[Scenario] = &[
        // One Crossroads makes the {B} for 1 life, and the other's {C} costs no life.
        Scenario::new("Corrupted Crossroads pays 1 life for a devoid spell's color")
            .interaction(&[Card::SlaughterDrone])
            .battlefield(P0, &[CROSSROADS, CROSSROADS])
            .hand(P0, &[Card::SlaughterDrone])
            .actions(&[
                ME.casts(Card::SlaughterDrone),
                ME.tapped(CROSSROADS, 2),
                ME.life(19),
                Resolve,
                ME.controls(Card::SlaughterDrone, 1),
            ]),
        // Mind Stone is colorless and has no devoid, so only the free {C} pays for it.
        Scenario::new("Corrupted Crossroads casts an artifact without devoid for no life")
            .interaction(&[Card::MindStone])
            .battlefield(P0, &[CROSSROADS, CROSSROADS])
            .hand(P0, &[Card::MindStone])
            .actions(&[
                ME.casts(Card::MindStone),
                ME.tapped(CROSSROADS, 2),
                ME.life(20),
                Resolve,
                ME.controls(Card::MindStone, 1),
            ]),
    ];
}
