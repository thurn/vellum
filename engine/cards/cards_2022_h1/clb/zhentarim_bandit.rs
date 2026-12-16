// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhentarim Bandit {1}{B}
//! Creature — Halfling Rogue, 2/1
//!
//! Whenever this creature attacks, you may pay 1 life. If you do, create a Treasure token. (It's an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ZhentarimBandit
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
        if_then(if_you_do(), &create_tokens(you(), &TREASURE, 1)),
    ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const BANDIT: &str = Card::ZhentarimBandit;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zhentarim Bandit attacks and pays 1 life for an untapped Treasure")
            .battlefield(P0, &[BANDIT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BANDIT),
                ME.yes(),
                ME.life(19),
                ME.controls(TREASURE_TOKEN, 1),
                ME.tapped(TREASURE_TOKEN, 0),
            ]),
        Scenario::new("Zhentarim Bandit attacks and declines to pay 1 life")
            .battlefield(P0, &[BANDIT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BANDIT),
                ME.no(),
                ME.life(20),
                ME.controls(TREASURE_TOKEN, 0),
            ]),
        Scenario::new("Zhentarim Bandit paying 1 life at 1 life makes its controller lose")
            .life(P0, 1)
            .battlefield(P0, &[BANDIT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BANDIT),
                ME.yes(),
                wins(THEM),
            ]),
        Scenario::new("Two Zhentarim Bandits attacking ask twice")
            .battlefield(P0, &[BANDIT, BANDIT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BANDIT),
                ME.attacks_with(BANDIT),
                ME.yes(),
                ME.yes(),
                ME.life(18),
                ME.controls(TREASURE_TOKEN, 2),
            ]),
        Scenario::new("The Treasure pays for a white spell")
            .interaction(&[Card::SwordsToPlowshares])
            .battlefield(P0, &[BANDIT])
            .hand(P0, &[Card::SwordsToPlowshares])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BANDIT),
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(Card::SwordsToPlowshares),
                ME.controls(TREASURE_TOKEN, 0),
                Resolve,
                ME.has(Zone::Exile, BANDIT, 1),
            ]),
    ];
}
