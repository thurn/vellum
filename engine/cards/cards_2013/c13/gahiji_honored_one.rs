// Generated from the card store by `just card header`: notes go below the end marker.
//! Gahiji, Honored One {2}{R}{G}{W}
//! Legendary Creature — Beast, 4/4
//!
//! Whenever a creature attacks one of your opponents or a planeswalker an opponent controls, that
//! creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ATTACKS_AN_OPPONENT: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingPlayerOrPlaneswalkers(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::GahijiHonoredOne
    .abilities(&[Ability::triggered(&ATTACKS_AN_OPPONENT).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Gahiji pumps another player's creature that attacks an opponent of Gahiji's controller",
    )
    .seats(3)
    .battlefield(P0, &[Card::GahijiHonoredOne])
    .battlefield(P1, &[Card::GrizzlyBears, Card::EliteVanguard])
    .at(1, P1, TurnStep::PrecombatMain)
    .actions(&[
        THEM.attacks_with(Card::GrizzlyBears),
        at(THEM, Player(P2)),
        THEM.attacks_with(Card::EliteVanguard),
        at(THEM, ME),
        Resolve,
        THEM.pt(Card::GrizzlyBears, 4, 2),
        THEM.pt(Card::EliteVanguard, 2, 1),
    ])];
}
