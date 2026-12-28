// Generated from the card store by `just card header`: notes go below the end marker.
//! Xantcha, Sleeper Agent {1}{B}{R}
//! Legendary Creature — Phyrexian Minion, 5/5
//!
//! Xantcha enters under the control of an opponent of your choice.
//! Xantcha attacks each combat if able and can't attack its owner or planeswalkers its owner
//! controls.
//! {3}: Xantcha's controller loses 2 life and you draw a card. Any player may activate this
//! ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XantchaSleeperAgent
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_UNDER_CHOSEN_OPPONENT),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackItsOwnerOrPlaneswalkers(Objects::This),
            when: When::Never,
        })
        .in_paragraph_before(),
        // Whoever activates it is "you", and may be the player who controls Xantcha.
        Ability::activated(Cost::mana(mana("{3}")))
            .any_player()
            .effect(&sequence(&[
                lose_life(controller_of(this()), 2),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(3).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const XANTCHA: &str = Card::XantchaSleeperAgent;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 608.2h: the player who last controlled Xantcha loses the life, though she has left.
        Scenario::new("her last controller loses 2 life once she has left")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[XANTCHA, Card::Unsummon])
            .library(P0, &[Card::Island, Card::Island])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(XANTCHA),
                Resolve,
                THEM.controls(XANTCHA, 1),
                ME.activates(XANTCHA, 3),
                ME.casts(Card::Unsummon),
                Resolve,
                ME.has(Zone::Hand, XANTCHA, 1),
                Resolve,
                THEM.life(18),
                ME.life(20),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
    ];
}
