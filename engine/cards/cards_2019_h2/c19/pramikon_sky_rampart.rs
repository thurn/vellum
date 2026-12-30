// Generated from the card store by `just card header`: notes go below the end marker.
//! Pramikon, Sky Rampart {U}{R}{W}
//! Legendary Creature — Wall, 1/5
//!
//! Flying, defender
//! As Pramikon enters, choose left or right.
//! Each player may attack only the nearest opponent in the chosen direction and planeswalkers
//! controlled by that opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SeatDirection;

/// "Each player may attack only the nearest opponent in [this] direction."
const fn nearest(direction: SeatDirection) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::AttackNearest(direction),
        when: When::AsUsual,
    }
}
static LEFT: RuleChange = nearest(SeatDirection::Left);
static RIGHT: RuleChange = nearest(SeatDirection::Right);

pub static CARD: CardDef = Printed::PramikonSkyRampart
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .anchors(&["left", "right"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::rule_change(&LEFT).anchored(0),
        Ability::rule_change(&RIGHT).anchored(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRAMIKON: &str = Card::PramikonSkyRampart;
    const PLAIN: &str = Prop::Vanilla;
    const LANDS: [&str; 3] = [Card::Island, Card::Mountain, Card::Plains];

    const CAST_BESIDE_AN_ATTACKER: Scenario = Scenario::new("Pramikon and an attacker")
        .seats(3)
        .battlefield(
            P0,
            &[Card::Island, Card::Mountain, Card::Plains, PLAIN],
        )
        .hand(P0, &[PRAMIKON]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST_BESIDE_AN_ATTACKER
            .titled("Pramikon's left is the next player")
            .actions(&[
                ME.casts(PRAMIKON),
                Resolve,
                ME.chooses_anchor("left"),
                ME.attacks_with(PLAIN),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                Player(P2).life(20),
            ]),
        CAST_BESIDE_AN_ATTACKER
            .titled("Pramikon's right is the previous player")
            .actions(&[
                ME.casts(PRAMIKON),
                Resolve,
                ME.chooses_anchor("right"),
                ME.attacks_with(PLAIN),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                Player(P2).life(18),
            ]),
        // Left and right are different opponents, so the second player can attack nobody.
        Scenario::new("two Pramikons that disagree stop every attack")
            .seats(3)
            .battlefield(P0, &LANDS)
            .hand(P0, &[PRAMIKON])
            .battlefield(P1, &[Card::Island, Card::Mountain, Card::Plains, PLAIN])
            .hand(P1, &[PRAMIKON])
            .actions(&[
                ME.casts(PRAMIKON),
                Resolve,
                ME.chooses_anchor("left"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(PRAMIKON),
                Resolve,
                THEM.chooses_anchor("right"),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(20),
            ]),
    ];
}
