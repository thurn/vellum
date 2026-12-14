// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxathid {1}{B}{B}
//! Creature — Elemental, 7/7
//!
//! As this creature enters, choose an opponent.
//! This creature gets -1/-1 for each card in the chosen player's hand.
// End of the generated card header.

use crate::prelude::*;

const CHOSEN_HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::Chosen,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::Nyxathid
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::minus_pt_by(&CHOSEN_HAND, &CHOSEN_HAND)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NYXATHID: &str = Card::Nyxathid;
    const CHART: &str = Card::ChartACourse;
    const MAGIC: &str = Card::ControlMagic;
    const SHAPESHARER: &str = Card::Shapesharer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nyxathid dies on entry when the opponent holds seven cards")
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[NYXATHID])
            .hand(P1, &[Card::Island; 7])
            .actions(&[
                ME.casts(NYXATHID),
                Resolve,
                ME.controls(NYXATHID, 0),
                ME.has(Zone::Graveyard, NYXATHID, 1),
            ]),
        Scenario::new("Nyxathid shrinks on the opponent's draw and grows as they spend cards")
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[NYXATHID, Card::Plains, Prop::Artifact])
            .hand(P1, &[Card::Island, Card::Island, Prop::Vanilla])
            .actions(&[
                ME.casts(NYXATHID),
                Resolve,
                ME.pt(NYXATHID, 4, 4),
                ME.plays(Card::Plains),
                ME.pt(NYXATHID, 4, 4),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(NYXATHID, 3, 3),
                THEM.plays(Card::Island),
                ME.pt(NYXATHID, 4, 4),
                THEM.casts(Prop::Vanilla),
                Resolve,
                THEM.has_cards(Zone::Hand, 2),
                ME.pt(NYXATHID, 5, 5),
            ]),
        Scenario::new("Nyxathid still counts the chosen player's hand after that player steals it")
            .interaction(&[MAGIC])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P0, &[NYXATHID, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[MAGIC, Card::Island])
            .actions(&[
                ME.casts(NYXATHID),
                Resolve,
                ME.pt(NYXATHID, 5, 5),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(MAGIC),
                Resolve,
                ME.controls(NYXATHID, 0),
                THEM.pt(NYXATHID, 5, 5),
                THEM.plays(Card::Island),
                THEM.pt(NYXATHID, 6, 6),
            ]),
        Scenario::new("A creature that becomes a copy of Nyxathid has no chosen opponent")
            .interaction(&[SHAPESHARER, Card::MetallicMimic])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(
                P1,
                &[
                    SHAPESHARER,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[NYXATHID, Card::Swamp])
            .hand(P1, &[Card::MetallicMimic, Card::Island])
            .actions(&[
                ME.casts(NYXATHID),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::MetallicMimic),
                Resolve,
                THEM.chooses_named("Shapeshifter"),
                THEM.activates(SHAPESHARER, 0),
                THEM.targets(Card::MetallicMimic),
                THEM.targets(NYXATHID),
                Resolve,
                ME.pt(NYXATHID, 5, 5),
                THEM.pt(NYXATHID, 7, 7),
            ]),
        Scenario::new(
            "Nyxathid survives when Chart a Course briefly brings the opponent to seven cards",
        )
        .interaction(&[CHART])
        .battlefield(P0, &[Card::Swamp; 3])
        .battlefield(P1, &[Card::Island; 2])
        .hand(P0, &[NYXATHID])
        .hand(
            P1,
            &[
                CHART,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P1, &[Card::Island, Card::Island, Card::Plains])
        .actions(&[
            ME.casts(NYXATHID),
            Resolve,
            ME.pt(NYXATHID, 2, 2),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.has_cards(Zone::Hand, 6),
            THEM.casts(CHART),
            Resolve,
            THEM.picks(Card::Plains),
            THEM.has_cards(Zone::Hand, 6),
            ME.pt(NYXATHID, 1, 1),
        ]),
    ];
}
