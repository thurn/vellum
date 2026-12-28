// Generated from the card store by `just card header`: notes go below the end marker.
//! Booby Trap {6}
//! Artifact
//!
//! As this artifact enters, choose an opponent and a card name other than a basic land card name.
//! The chosen player reveals each card they draw.
//! When the chosen player draws a card with the chosen name, sacrifice this artifact. If you do,
//! this artifact deals 10 damage to that player.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
]));

pub static CARD: CardDef = Printed::BoobyTrap
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::replacing(&Replacement::choose_name_as_enters_among(&NOT_BASIC_LAND)),
        Ability::rule_change(&RuleChange {
            players: Players::Chosen,
            what: Governed::Player(PlayerRules::DRAWS_REVEALED),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DRAWS_CHOSEN_NAME).effect(&sequence(&[
            sacrifice(this()),
            if_then(if_you_do(), &deal_damage_to(that_player(), 10)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAP: &str = Card::BoobyTrap;
    const ISLAND: &str = Card::Island;
    const RECALL: &str = Card::AncestralRecall;
    const NAMED: &str = Prop::Vanilla;
    /// Mana for Booby Trap and Ancestral Recall.
    const SEVEN: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

    /// P0 casts Booby Trap in their first turn. P1 is the one opponent, so only the name is asked.
    const fn trap(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[TRAP])
    }

    pub const SCENARIOS: &[Scenario] = &[
        trap("the chosen player draws the named card and is dealt 10 damage")
            .library(P1, &[NAMED, ISLAND])
            .actions(&[
                ME.casts(TRAP),
                Resolve,
                ME.names(NAMED),
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, TRAP, 1),
                THEM.life(10),
            ]),
        trap("the chosen player drawing a card with another name does not trigger it")
            .library(P1, &[ISLAND, NAMED])
            .actions(&[
                ME.casts(TRAP),
                Resolve,
                ME.names(NAMED),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(TRAP, 1),
                THEM.life(20),
            ]),
        trap("its controller drawing the named card does not trigger it")
            .interaction(&[RECALL])
            .battlefield(P0, SEVEN)
            .hand(P0, &[TRAP, RECALL])
            .library(P0, &[NAMED, ISLAND, ISLAND])
            .actions(&[
                ME.casts(TRAP),
                Resolve,
                ME.names(NAMED),
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                stack(0),
                ME.has(Zone::Hand, NAMED, 1),
                ME.controls(TRAP, 1),
                ME.life(20),
            ]),
        // The rulings: each card is looked at as it is drawn, the abilities go on the stack once
        // the instruction is done, and only the first of them can sacrifice Booby Trap.
        trap("two named cards drawn at once trigger it twice and deal 10 damage once")
            .interaction(&[RECALL])
            .battlefield(P0, SEVEN)
            .hand(P0, &[TRAP, RECALL])
            .library(P1, &[NAMED, ISLAND, NAMED])
            .actions(&[
                ME.casts(TRAP),
                Resolve,
                ME.names(NAMED),
                ME.casts(RECALL),
                ME.targets_player(THEM),
                Resolve,
                THEM.has_cards(Zone::Hand, 3),
                stack(2),
                Resolve,
                THEM.life(10),
                ME.has(Zone::Graveyard, TRAP, 1),
                Resolve,
                THEM.life(10),
            ]),
        trap("no damage is dealt when it has left before its ability resolves")
            .interaction(&[RECALL, Card::Shatter])
            .battlefield(P0, SEVEN)
            .hand(P0, &[TRAP, RECALL])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::Shatter])
            .library(P1, &[NAMED, ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(TRAP),
                Resolve,
                ME.names(NAMED),
                ME.casts(RECALL),
                ME.targets_player(THEM),
                Resolve,
                stack(1),
                ME.passes(),
                THEM.casts(Card::Shatter),
                Resolve,
                // Its ability has resolved too, and P1's turn begins.
                ME.has(Zone::Graveyard, TRAP, 1),
                stack(0),
                THEM.life(20),
            ]),
    ];
}
