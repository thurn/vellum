// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Chamber {3}{W}
//! World Enchantment
//!
//! As this enchantment enters, you and an opponent each choose a card name other than a basic land
//! card name.
//! Spells with the chosen names can't be cast and lands with the chosen names can't be played.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
]));

pub static CARD: CardDef = Printed::NullChamber
    .abilities(&[
        Ability::replacing(&Replacement::choose_names_with_opponent_as_enters(
            NOT_BASIC_LAND,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayLandsNamed(Named::Chosen),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMBER: &str = Card::NullChamber;
    const SHOCK: &str = Card::Shock;
    const BEARS: &str = Prop::GreenCreature;
    const TUNDRA: &str = Prop::NonbasicLand;

    const CHOOSING: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Plains; 4])
        .hand(P0, &[CHAMBER])
        .battlefield(P1, &[Card::Mountain, Card::Forest, Card::Forest])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        CHOOSING
            .titled("both names are banned for the player who chose neither of them")
            .interaction(&[SHOCK])
            .hand(P1, &[SHOCK, BEARS])
            .actions(&[
                ME.casts(CHAMBER),
                Resolve,
                ME.names(SHOCK),
                THEM.names(BEARS),
                ME.controls(CHAMBER, 1),
                advance_to(2, TurnStep::PrecombatMain),
                // To pass, or to play the Swamp drawn.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
        CHOOSING
            .titled("a land with a chosen name can't be played")
            .hand(P1, &[TUNDRA])
            .library(P1, &[BEARS, BEARS])
            .battlefield(P1, &[])
            .actions(&[
                ME.casts(CHAMBER),
                Resolve,
                ME.names(TUNDRA),
                THEM.names(CHAMBER),
                advance_to(2, TurnStep::End),
                THEM.has(Zone::Hand, TUNDRA, 1),
            ]),
        CHOOSING
            .titled("both players may choose the same name")
            .interaction(&[SHOCK])
            .hand(P1, &[SHOCK, BEARS])
            .actions(&[
                ME.casts(CHAMBER),
                Resolve,
                ME.names(SHOCK),
                THEM.names(SHOCK),
                advance_to(2, TurnStep::PrecombatMain),
                // To pass, to play the Swamp drawn, or to cast the Bears.
                THEM.deciding(DecisionKind::Priority, 3),
            ]),
    ];
}
