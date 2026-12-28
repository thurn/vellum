// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Gateway {5}
//! Artifact
//!
//! Tap two untapped creatures you control: You may put a creature card from your hand that shares a
//! creature type with each creature tapped this way onto the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticGateway
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::tap_n(
        Filter::Types(Types::CREATURE),
        2,
    )]))
    .effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::SharesCreatureTypeWithObjects(&Objects::Paid(CostAction::Tap)),
                ]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GATEWAY: &str = Card::CrypticGateway;
    /// An Elf Druid.
    const DRUID: &str = Card::LlanowarElves;
    /// An Elf Scout.
    const SCOUT: &str = Card::NorwoodRanger;
    /// An Elf Warrior.
    const WARRIOR: &str = Card::ElvishWarrior;
    /// A Goblin Warrior.
    const GOBLIN: &str = Card::GoblinPiker;

    pub const SCENARIOS: &[Scenario] = &[
        // The two creatures tapped share no type with each other. The Elf Warrior shares Elf with
        // one and Warrior with the other, and the Elf Scout shares nothing with the Goblin.
        Scenario::new(
            "Cryptic Gateway puts in only a creature that shares a type with each tapped",
        )
        .interaction(&[DRUID, SCOUT, WARRIOR, GOBLIN])
        .battlefield(P0, &[GATEWAY, DRUID, GOBLIN])
        .hand(P0, &[WARRIOR, SCOUT])
        .actions(&[
            ME.activates(GATEWAY, 0),
            ME.picks(DRUID),
            ME.tapped(DRUID, 1),
            ME.tapped(GOBLIN, 1),
            Resolve,
            ME.picks_up_to(WARRIOR),
            ME.controls(WARRIOR, 1),
            ME.has(Zone::Hand, SCOUT, 1),
        ]),
        Scenario::new(
            "Cryptic Gateway puts in no creature that shares a type with only one tapped",
        )
        .interaction(&[DRUID, SCOUT, GOBLIN])
        .battlefield(P0, &[GATEWAY, DRUID, GOBLIN])
        .hand(P0, &[SCOUT])
        .actions(&[
            ME.activates(GATEWAY, 0),
            ME.picks(DRUID),
            Resolve,
            ME.has(Zone::Hand, SCOUT, 1),
            ME.controls(SCOUT, 0),
        ]),
        // The tapped Goblin goes back to its owner's hand in response, and is still read as the
        // Goblin Warrior it was on the battlefield.
        Scenario::new("Cryptic Gateway reads a tapped creature that has left as it last was")
            .interaction(&[DRUID, SCOUT, WARRIOR, GOBLIN])
            .battlefield(P0, &[GATEWAY, DRUID, GOBLIN])
            .hand(P0, &[WARRIOR, SCOUT])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(GATEWAY, 0),
                ME.picks(DRUID),
                THEM.casts(Prop::Removal),
                THEM.targets(GOBLIN),
                Resolve,
                ME.has(Zone::Hand, GOBLIN, 1),
                Resolve,
                ME.picks_up_to(WARRIOR),
                ME.controls(WARRIOR, 1),
            ]),
        // The second activation resolves first and reads the two Goblins, then the first reads the
        // two Elves.
        Scenario::new("Two activations of Cryptic Gateway each read the creatures they tapped")
            .interaction(&[DRUID, SCOUT, GOBLIN])
            .battlefield(P0, &[GATEWAY, DRUID, SCOUT, GOBLIN, GOBLIN])
            .hand(P0, &[DRUID, GOBLIN])
            .actions(&[
                ME.activates(GATEWAY, 0),
                ME.picks(DRUID),
                ME.picks(SCOUT),
                ME.activates(GATEWAY, 0),
                stack(2),
                Resolve,
                ME.picks_up_to(GOBLIN),
                ME.controls(GOBLIN, 3),
                Resolve,
                ME.picks_up_to(DRUID),
                ME.controls(DRUID, 2),
            ]),
    ];
}
