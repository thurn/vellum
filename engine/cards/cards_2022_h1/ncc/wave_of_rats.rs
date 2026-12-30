// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave of Rats {3}{B}
//! Creature — Rat, 4/2
//!
//! Trample
//! When this creature dies, if it dealt combat damage to a player this turn, return it to the
//! battlefield under its owner's control.
//! Blitz {4}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaveOfRats
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::DealtCombatDamageByThis(Players::EachPlayer))
            .effect(&return_to_battlefield(Objects::TriggeredOnIn(
                Zone::Graveyard,
            ))),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{4}{B}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAVE: &str = Card::WaveOfRats;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Wave of Rats returns after it dealt combat damage to a player")
            .interaction(&[Card::Shock])
            .battlefield(P0, &[WAVE, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Shock])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WAVE),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.casts(Card::Shock),
                ME.targets(WAVE),
                Resolve,
                ME.has(Zone::Graveyard, WAVE, 1),
                Resolve,
                ME.controls(WAVE, 1),
            ]),
        // The creature that returned is a new object, which has dealt no damage.
        Scenario::new("Wave of Rats that returned does not return again when it dies")
            .interaction(&[Card::Shock])
            .battlefield(P0, &[WAVE, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Shock, Card::Shock])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WAVE),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.casts(Card::Shock),
                ME.targets(WAVE),
                Resolve,
                ME.has(Zone::Graveyard, WAVE, 1),
                Resolve,
                ME.controls(WAVE, 1),
                ME.casts(Card::Shock),
                ME.targets(WAVE),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, WAVE, 1),
            ]),
        // Each creature remembers only its own damage: the Bear dealt some and Wave of Rats none.
        Scenario::new("Wave of Rats stays dead if another creature dealt the damage")
            .interaction(&[Card::Shock])
            .battlefield(P0, &[WAVE, Prop::GreenCreature, Card::Mountain])
            .hand(P0, &[Card::Shock])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(Card::Shock),
                ME.targets(WAVE),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, WAVE, 1),
            ]),
    ];
}
