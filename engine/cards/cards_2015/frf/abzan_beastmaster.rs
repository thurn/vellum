// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Beastmaster {2}{G}
//! Creature — Dog Shaman, 2/1
//!
//! At the beginning of your upkeep, draw a card if you control the creature with the greatest
//! toughness or tied for the greatest toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you control the creature with the greatest toughness or tied for the greatest toughness":
/// you control a creature, and the greatest toughness among yours is at least that among all.
const CONTROLS_THE_TOUGHEST: Condition = Condition::All(&[
    exists(&YOURS),
    Condition::Compare(
        Amount::Greatest(Stat::Toughness, &YOURS),
        Comparison::AtLeast,
        Amount::Greatest(Stat::Toughness, &permanents(creature())),
    ),
]);

const YOURS: Objects = permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)]));

pub static CARD: CardDef = Printed::AbzanBeastmaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            // Not an intervening "if" (CR 603.4: the "if" does not follow the trigger event), so the
            // creatures are compared only as the ability resolves.
            .effect(&if_then(CONTROLS_THE_TOUGHEST, &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTER: &str = Card::AbzanBeastmaster;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // Two creatures tied with an opponent's for the greatest toughness draw one card.
        Scenario::new("Abzan Beastmaster draws one card for a tie in toughness")
            .battlefield(P0, &[MASTER, BEARS, BEARS])
            .battlefield(P1, &[BEARS])
            .library(P0, &[Card::Island; 8])
            .library(P1, &[BEARS; 8])
            .actions(&[
                ME.done_attacking(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Abzan Beastmaster draws nothing while an opponent's creature is tougher")
            .battlefield(P0, &[MASTER])
            .battlefield(P1, &[BEARS])
            .library(P0, &[Card::Island; 8])
            .library(P1, &[BEARS; 8])
            .actions(&[
                ME.done_attacking(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
            ]),
        // With no creature on either side both greatest toughnesses are 0, and you still
        // control none of the creatures with it.
        Scenario::new("Abzan Beastmaster draws nothing once you control no creature")
            .interaction(&[BOLT])
            .battlefield(P0, &[MASTER, Card::Mountain])
            .hand(P0, &[BOLT])
            .library(P0, &[Card::Island; 8])
            .library(P1, &[BEARS; 8])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                ME.casts(BOLT),
                ME.targets(MASTER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
