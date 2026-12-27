// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolving Door {2}{G}
//! Artifact
//!
//! {1}, {T}, Sacrifice a creature: Count the colors of the sacrificed creature, then search your
//! library for a creature card that's exactly that many colors plus one. Exile that card, then
//! shuffle. You may cast the exiled card. Activate only as a sorcery.
// End of the generated card header.

use crate::prelude::*;

/// A creature card of exactly this many colors, exiled from your library.
const fn find(colors: u8) -> Effect {
    search(
        you(),
        Filter::All(match colors {
            1 => &[Filter::Types(Types::CREATURE), Filter::ColorCount(1)],
            2 => &[Filter::Types(Types::CREATURE), Filter::ColorCount(2)],
            3 => &[Filter::Types(Types::CREATURE), Filter::ColorCount(3)],
            4 => &[Filter::Types(Types::CREATURE), Filter::ColorCount(4)],
            5 => &[Filter::Types(Types::CREATURE), Filter::ColorCount(5)],
            _ => &[Filter::Types(Types::CREATURE), Filter::ColorCount(6)],
        }),
        Found::Exile,
    )
}

/// "If the sacrificed creature has [count] colors".
const fn sacrificed_colors(count: u8) -> Condition {
    Condition::Compare(
        Amount::ColorsOf(Objects::Paid(CostAction::Sacrifice)),
        Comparison::Equal,
        Amount::Fixed(count),
    )
}

pub static CARD: CardDef = Printed::EvolvingDoor
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .as_a_sorcery()
    .effect(&sequence(&[
        if_else(
            sacrificed_colors(0),
            &find(1),
            &if_else(
                sacrificed_colors(1),
                &find(2),
                &if_else(
                    sacrificed_colors(2),
                    &find(3),
                    &if_else(
                        sacrificed_colors(3),
                        &find(4),
                        &if_else(sacrificed_colors(4), &find(5), &find(6)),
                    ),
                ),
            ),
        ),
        may_cast_on(you(), those(), &CastTerms::PLAIN),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOOR: &str = Card::EvolvingDoor;

    /// A creature card of each number of colors from one to five, and other cards that share
    /// those numbers.
    const LIBRARY: &[&str] = &[
        Card::GeistOfTheMoors,
        Card::Watchwolf,
        Card::MantisRider,
        Card::AtraxaPraetorsVoice,
        Card::FusionElemental,
        Card::Oust,
        Card::LightningHelix,
        Card::AbzanCharm,
        Card::LeylineOfTheGuildpact,
    ];

    /// Sacrifices the only creature and finds `found`, the one card on offer. It stays in exile,
    /// because no land is left to cast it with.
    const fn finds(found: &'static str) -> [Action; 7] {
        [
            ME.activates(DOOR, 0),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(found),
            ME.has(Zone::Exile, found, 1),
            ME.has_cards(Zone::Exile, 1),
            ME.has_cards(Zone::Library, 8),
        ]
    }

    const fn door(name: &'static str, battlefield: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, battlefield)
            .library(P0, LIBRARY)
            .interaction(COLORED)
    }

    /// The cards of the library that have abilities, which no scenario uses.
    const COLORED: &[&str] = &[
        Card::AtraxaPraetorsVoice,
        Card::LightningHelix,
        Card::AbzanCharm,
        Card::LeylineOfTheGuildpact,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        door(
            "Evolving Door finds a one-color creature for a colorless one",
            &[DOOR, Card::Forest, Prop::ColorlessCreature],
        )
        .actions(&const { finds(Card::GeistOfTheMoors) }),
        door(
            "Evolving Door finds a creature of three colors for one of two",
            &[DOOR, Card::Forest, Prop::GreenWhiteCreature],
        )
        .actions(&const { finds(Card::MantisRider) }),
        door(
            "Evolving Door finds a creature of four colors for one of three",
            &[DOOR, Card::Forest, Card::MantisRider],
        )
        .actions(&const { finds(Card::AtraxaPraetorsVoice) }),
        door(
            "Evolving Door finds a creature of five colors for one of four",
            &[DOOR, Card::Forest, Card::AtraxaPraetorsVoice],
        )
        .actions(&const { finds(Card::FusionElemental) }),
        door(
            "Evolving Door finds nothing for a creature of five colors",
            &[DOOR, Card::Forest, Card::FusionElemental],
        )
        .interaction(&[
            Card::AtraxaPraetorsVoice,
            Card::LightningHelix,
            Card::AbzanCharm,
            Card::LeylineOfTheGuildpact,
            Card::CosisTrickster,
        ])
        .battlefield(P1, &[Card::CosisTrickster])
        .actions(&[
            ME.activates(DOOR, 0),
            Resolve,
            stack(1),
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 9),
        ]),
        // The green creature finds a card that isn't green, and the spell is paid for.
        door(
            "Evolving Door casts a found creature that shares no color",
            &[
                DOOR,
                Card::Forest,
                Card::Island,
                Card::Swamp,
                Prop::GreenCreature,
            ],
        )
        .library(
            P0,
            &[Card::Watchwolf, Card::TidehollowStrix, Card::MantisRider],
        )
        .interaction(&[])
        .actions(&[
            ME.activates(DOOR, 0),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 3),
            ME.picks_up_to(Card::TidehollowStrix),
            ME.chooses(DecisionKind::CastOffer, Card::TidehollowStrix),
            stack(1),
            ME.tapped(Card::Island, 1),
            ME.tapped(Card::Swamp, 1),
            Resolve,
            ME.controls(Card::TidehollowStrix, 1),
        ]),
        // The Keyrune is a colorless card, and black and green while it is a creature.
        door(
            "Evolving Door counts the colors a creature had on the battlefield",
            &[
                DOOR,
                Card::Forest,
                Card::Forest,
                Card::Swamp,
                Card::GolgariKeyrune,
            ],
        )
        .library(
            P0,
            &[Card::GeistOfTheMoors, Card::Watchwolf, Card::MantisRider],
        )
        .interaction(&[Card::GolgariKeyrune])
        .actions(&[
            ME.activates(Card::GolgariKeyrune, 1),
            Resolve,
            ME.activates(DOOR, 0),
            Resolve,
            ME.picks_up_to(Card::MantisRider),
            ME.has(Zone::Graveyard, Card::GolgariKeyrune, 1),
            ME.has(Zone::Exile, Card::MantisRider, 1),
        ]),
        // On a crowded phone, the Door lies beside the buttons of this choice.
        door(
            "Evolving Door counts the colors of the creature chosen among five",
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Swamp,
                Card::Swamp,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                DOOR,
                Card::GrizzlyBears,
                Card::Watchwolf,
                Prop::Vanilla,
                Card::MantisRider,
                Card::FusionElemental,
            ],
        )
        .hand(P0, &[Card::Plains, Prop::Instant, Card::WetlandSambar])
        .graveyard(P0, &[Prop::Instant])
        .battlefield(
            P1,
            &[
                Card::Island,
                Card::Island,
                Card::Swamp,
                Prop::Artifact,
                Card::GeistOfTheMoors,
                Card::WetlandSambar,
                Prop::Vanilla,
                Card::MantisRider,
                Card::Watchwolf,
                Card::FusionElemental,
            ],
        )
        .actions(&[
            ME.activates(DOOR, 0),
            ME.picks(Card::Watchwolf),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(Card::MantisRider),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Graveyard, Card::Watchwolf, 1),
            ME.has(Zone::Exile, Card::MantisRider, 1),
        ]),
    ];
}
