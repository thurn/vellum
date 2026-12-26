// Generated from the card store by `just card header`: notes go below the end marker.
//! Boarded Window {3}
//! Artifact
//!
//! Creatures attacking you get -1/-0.
//! At the beginning of each end step, if you were dealt 4 or more damage this turn, exile this
//! artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoardedWindow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::DamageTaken, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&exile(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINDOW: &str = Card::BoardedWindow;

    const SHOCKED: Scenario = Scenario::setup()
        .interaction(&[Card::Shock])
        .battlefield(P0, &[WINDOW])
        .hand(P1, &[Card::Shock]);

    pub const SCENARIOS: &[Scenario] = &[
        // Its ruling: "That damage needn't have been dealt all at once". Shock deals 2, and the
        // attacker with 3 power deals 2.
        SHOCKED
            .titled("Boarded Window adds combat damage and other damage of the turn")
            .battlefield(P1, &[Prop::Flier, Card::Mountain])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::Shock),
                THEM.targets_player(ME),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(16),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                ME.has(Zone::Exile, WINDOW, 1),
            ]),
        SHOCKED
            .titled("Boarded Window stays after 3 damage in a turn")
            .battlefield(P1, &[Prop::GreenCreature, Card::Mountain])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::Shock),
                THEM.targets_player(ME),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(17),
                advance_to(2, TurnStep::End),
                stack(0),
                ME.controls(WINDOW, 1),
            ]),
    ];
}
