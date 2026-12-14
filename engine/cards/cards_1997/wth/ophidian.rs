// Generated from the card store by `just card header`: notes go below the end marker.
//! Ophidian {2}{U}
//! Creature — Snake, 1/3
//!
//! Whenever this creature attacks and isn't blocked, you may draw a card. If you do, this creature
//! assigns no combat damage this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ophidian
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(
                if_you_do(),
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OPHIDIAN: &str = Card::Ophidian;

    /// Ophidian attacks; P0's next draw is Grizzly Bears.
    const fn attacking(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[OPHIDIAN])
            .library(P0, &[Prop::GreenCreature, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Declining the draw: it deals its 1 damage as usual.
        attacking("Ophidian that draws nothing deals its damage").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OPHIDIAN),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.no(),
            ME.has_cards(Zone::Hand, 0),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
        ]),
        // Blocked, it does not trigger: no card is drawn.
        attacking("blocked Ophidian draws nothing")
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OPHIDIAN),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has_cards(Zone::Hand, 0),
                THEM.controls(Prop::GreenCreature, 1),
                THEM.life(20),
            ]),
    ];
}
