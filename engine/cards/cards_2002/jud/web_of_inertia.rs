// Generated from the card store by `just card header`: notes go below the end marker.
//! Web of Inertia {2}{U}
//! Enchantment
//!
//! At the beginning of combat on each opponent's turn, that player may exile a card from their
//! graveyard. If the player doesn't, creatures they control can't attack you this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEIR_CREATURES_CANT_ATTACK_YOU: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttackYou(permanents(creature())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::WebOfInertia
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachOpponent,
    ))
    .effect(&sequence(&[
        may_pay_cost(
            that_player(),
            Cost::of_parts(&[CostPart::exile(1, Zone::Graveyard, Filter::Any)]),
        ),
        if_then(
            Condition::Not(&Condition::Did),
            &change_rule(&THEIR_CREATURES_CANT_ATTACK_YOU, Duration::EndOfTurn),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WEB: &str = Card::WebOfInertia;

    pub const SCENARIOS: &[Scenario] = &[
        // "A creature that can't attack you can still attack a planeswalker you control."
        Scenario::new("Web of Inertia leaves its controller's planeswalker open to attack")
            .battlefield(P0, &[Prop::Vanilla])
            .graveyard(P0, &[Card::Island])
            .permanents(
                P1,
                &[
                    Permanent::new(WEB),
                    Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 3),
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.no(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(20),
                THEM.has_loyalty(Prop::Planeswalker, 1),
            ]),
        Scenario::new("Declining Web of Inertia keeps creatures from attacking its controller")
            .battlefield(P0, &[Prop::Vanilla])
            .graveyard(P0, &[Card::Island])
            .battlefield(P1, &[WEB])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
