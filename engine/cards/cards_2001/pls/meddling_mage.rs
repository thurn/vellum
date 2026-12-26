// Generated from the card store by `just card header`: notes go below the end marker.
//! Meddling Mage {W}{U}
//! Creature — Human Wizard, 2/2
//!
//! As this creature enters, choose a nonland card name.
//! Spells with the chosen name can't be cast.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeddlingMage
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGE: &str = Card::MeddlingMage;
    const BOLT: &str = Card::LightningBolt;
    const GIANT: &str = Card::BonecrusherGiant;
    const FERAL: &str = Card::StormshriekFeral;

    const MAGE_SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Plains, Card::Island])
        .hand(P0, &[MAGE]);
    const ADVENTURE: Scenario = MAGE_SETUP
        .interaction(&[GIANT])
        .battlefield(P1, &[Card::Mountain; 3])
        .library(P1, &[GIANT]);
    const OMEN: Scenario = MAGE_SETUP
        .interaction(&[FERAL])
        .battlefield(P1, &[Card::Mountain; 5])
        .library(P1, &[FERAL]);

    pub const SCENARIOS: &[Scenario] = &[
        // Every player is stopped, the Mage's controller too: neither player can cast
        // Lightning Bolt once it is named.
        Scenario::new("Meddling Mage naming Lightning Bolt stops each player casting it")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .hand(P0, &[MAGE, BOLT, Card::Island])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.names(BOLT),
                ME.controls(MAGE, 1),
                // P0 may pass or play the Island, and not cast Bolt with the Mountain. The
                // Island keeps the priority a decision: a player who could only pass isn't
                // asked.
                ME.deciding(DecisionKind::Priority, 2),
                ME.passes(),
                advance_to(2, TurnStep::PrecombatMain),
                // P1 may pass or play the Island drawn, and not cast Bolt.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
        // The name of a land is not offered: only the Mage, Bolt and "another card".
        Scenario::new("Meddling Mage offers only nonland names")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Plains, Card::Island])
            .hand(P0, &[MAGE, BOLT])
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.names_another_card(),
                ME.controls(MAGE, 1),
            ]),
        // The opponent draws the card and has mana to cast either spell. The only
        // priority choices are to pass or to cast the spell whose name the Mage did not choose.
        ADVENTURE
            .titled("Naming Stomp leaves Bonecrusher Giant castable")
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.names("Stomp"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.deciding(DecisionKind::Priority, 2),
                THEM.casts(GIANT),
                Resolve,
                THEM.controls(GIANT, 1),
            ]),
        ADVENTURE
            .titled("Naming Bonecrusher Giant leaves Stomp castable")
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.names(GIANT),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.deciding(DecisionKind::Priority, 2),
                THEM.casts_face(GIANT, FaceIx::BACK),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
            ]),
        OMEN.titled("Naming Flush Out leaves Stormshriek Feral castable")
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.names("Flush Out"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.deciding(DecisionKind::Priority, 2),
                THEM.casts(FERAL),
                Resolve,
                THEM.controls(FERAL, 1),
            ]),
        OMEN.titled("Naming Stormshriek Feral leaves Flush Out castable")
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.names(FERAL),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.deciding(DecisionKind::Priority, 2),
                THEM.casts_face(FERAL, FaceIx::BACK),
                Resolve,
                THEM.has(Zone::Library, FERAL, 1),
            ]),
    ];
}
