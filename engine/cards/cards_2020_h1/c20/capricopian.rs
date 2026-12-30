// Generated from the card store by `just card header`: notes go below the end marker.
//! Capricopian {X}{G}
//! Creature — Goat Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {2}: Put a +1/+1 counter on this creature, then you may reselect which player this creature is
//! attacking. Only the player this creature is attacking may activate this ability and only during
//! the declare attackers step. (It can't attack its controller.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Capricopian
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{2}")))
            .any_player()
            .only_if(&Condition::All(&[
                Condition::During {
                    turn: None,
                    point: TurnPoint::Step(TurnStep::DeclareAttackers),
                },
                Condition::Is(this(), Filter::AttackingPlayer(&Players::You)),
            ]))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                Effect::Keyword(&KeywordEffect::Combat(
                    CombatEffect::ReselectAttackedPlayer(this()),
                )),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAPRICOPIAN: &str = Card::Capricopian;

    const fn reselects(chooser: Player, new: Player) -> Action {
        chooser.answers(
            DecisionKind::AttackTarget,
            Pick::Player { player: new.seat() },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The attacked player sends it to the third player, who may send it back.
        Scenario::new("Each attacked player in turn may send it to another opponent")
            .seats(3)
            .permanents(
                P0,
                &[Permanent::new(CAPRICOPIAN).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .battlefield(P2, &[Card::Island, Card::Island])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .actions(&[
                ME.attacks_with(CAPRICOPIAN),
                reselects(ME, THEM),
                THEM.activates(CAPRICOPIAN, 1),
                Resolve,
                reselects(THEM, Player(P2)),
                ME.counters(CAPRICOPIAN, CounterKind::PlusOne, 3),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                Player(P2).life(17),
            ]),
    ];
}
