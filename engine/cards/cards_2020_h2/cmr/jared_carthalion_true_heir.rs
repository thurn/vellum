// Generated from the card store by `just card header`: notes go below the end marker.
//! Jared Carthalion, True Heir {R}{G}{W}
//! Legendary Creature — Human Warrior, 3/3
//!
//! When Jared Carthalion enters, target opponent becomes the monarch. You can't become the monarch
//! this turn.
//! If damage would be dealt to Jared Carthalion while you're the monarch, prevent that damage and
//! put that many +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaredCarthalionTrueHeir
    .abilities(&[
        when_enters(&sequence(&[
            become_monarch(target_player()),
            change_rule(
                &RuleChange {
                    players: you(),
                    what: Governed::Player(PlayerRules::CANT_BECOME_MONARCH),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))
        .target(&TargetSpec::opponent()),
        Ability::replacing(&Replacement::prevents_damage_for_counters(
            CounterKind::PlusOne,
        ))
        .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("combat damage to the monarch doesn't make you monarch that turn")
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Forest,
                        Card::Plains,
                        Prop::GreenCreature,
                    ],
                )
                .library(P0, &[Card::Plains; 4])
                .library(P1, &[Card::Forest; 4])
                .hand(P0, &[Card::JaredCarthalionTrueHeir])
                .actions(&[
                    ME.casts(Card::JaredCarthalionTrueHeir),
                    Resolve,
                    Resolve,
                    THEM.designation(PlayerDesignation::Monarch, true),
                    ME.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.designation(PlayerDesignation::Monarch, true),
                    ME.designation(PlayerDesignation::Monarch, false),
                ]),
        ];
}
