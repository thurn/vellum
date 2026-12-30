// Generated from the card store by `just card header`: notes go below the end marker.
//! Spy Kit {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has all names of nonlegendary creature cards in addition to its
//! name.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLEGENDARY_CREATURE_CARDS: Filter = Filter::All(&[
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    creature(),
]);

pub static CARD: CardDef = Printed::SpyKit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AllNames(&NONLEGENDARY_CREATURE_CARDS),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIT: &str = Card::SpyKit;
    const BEARS: &str = Card::GrizzlyBears;
    const ISLAND: &str = Card::Island;

    /// P0's Prop::Vanilla carries Spy Kit once its ability resolves.
    const fn equipping(name: &'static str, interaction: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .interaction(interaction)
            .battlefield(P1, &[ISLAND, ISLAND])
            .hand(P1, &[Card::EchoingTruth])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // "All other nonland permanents with the same name as that permanent": the equipped
        // creature has the name of any nonlegendary creature card.
        equipping(
            "the equipped creature has the name of each nonlegendary creature card",
            &[Card::EchoingTruth],
        )
        .battlefield(P0, &[KIT, Prop::Vanilla, BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.activates(KIT, 1),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.passes(),
            THEM.casts(Card::EchoingTruth),
            THEM.targets(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            ME.controls(KIT, 1),
        ]),
        equipping(
            "the equipped creature has no legendary creature card's name",
            &[Card::EchoingTruth, Card::IsamaruHoundOfKonda],
        )
        .battlefield(
            P0,
            &[
                KIT,
                Prop::Vanilla,
                Card::IsamaruHoundOfKonda,
                ISLAND,
                ISLAND,
            ],
        )
        .actions(&[
            ME.activates(KIT, 1),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.passes(),
            THEM.casts(Card::EchoingTruth),
            THEM.targets(Card::IsamaruHoundOfKonda),
            ME.has(Zone::Hand, Card::IsamaruHoundOfKonda, 1),
            ME.controls(Prop::Vanilla, 1),
        ]),
        // Spy Kit gives its creature names and makes no other legendary, so the legend rule takes
        // neither.
        Scenario::new("a nonlegendary creature and a legend with Spy Kit both stay")
            .interaction(&[Card::IsamaruHoundOfKonda])
            .battlefield(P0, &[KIT, Card::IsamaruHoundOfKonda, BEARS, ISLAND, ISLAND])
            .actions(&[
                ME.activates(KIT, 1),
                ME.targets(Card::IsamaruHoundOfKonda),
                Resolve,
                ME.pt(Card::IsamaruHoundOfKonda, 3, 3),
                ME.controls(Card::IsamaruHoundOfKonda, 1),
                ME.controls(BEARS, 1),
            ]),
        // P1's Spy Kit, and a chosen name: Pithing Needle names a creature card that is not there.
        Scenario::new("a chosen nonlegendary creature card's name is the equipped creature's")
            .interaction(&[Card::PithingNeedle, Card::ProdigalSorcerer])
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[KIT, ISLAND, ISLAND, Card::ProdigalSorcerer])
            .hand(P0, &[Card::PithingNeedle, BEARS])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.casts(Card::PithingNeedle),
                Resolve,
                ME.names(BEARS),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(Card::ProdigalSorcerer, true),
                THEM.activates(KIT, 1),
                Resolve,
                THEM.pt(Card::ProdigalSorcerer, 2, 2),
                THEM.can_activate(Card::ProdigalSorcerer, false),
            ]),
    ];
}
