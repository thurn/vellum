// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinkdrinker Bandit {3}{B}
//! Creature — Goblin Rogue, 2/1
//!
//! Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Goblin or Rogue.)
//! Whenever a Rogue you control attacks and isn't blocked, it gets +2/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

const ROGUE: Filter = Filter::All(&[Filter::Subtype(Subtype::Rogue), yours()]);
static UNBLOCKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::AttacksAndIsntBlocked,
    vellum_card::Subject::A(ROGUE),
);

pub static CARD: CardDef = Printed::StinkdrinkerBandit
    .abilities(&[Ability::triggered(&UNBLOCKED).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(2, 1)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{1}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Stinkdrinker Bandit pumps each unblocked Rogue when the attack is split between two players")
    .interaction(&[Card::Pestermite])
    .at(1, P0, TurnStep::Upkeep)
    .seats(4)
    .life(P0, 40)
    .battlefield(P0, &[Card::StinkdrinkerBandit, Card::Pestermite])
    .life(P1, 40)
    .life(P2, 40)
    .life(P3, 40)
    .actions(&[
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, Card::Pestermite),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P3 }),
        Action::choose(P0, DecisionKind::Attacker, Card::StinkdrinkerBandit),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
        Action::choose(P0, DecisionKind::TriggerOrder, Card::StinkdrinkerBandit),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::assert(Assertion::Pt { player: P0, card: Card::StinkdrinkerBandit, token: false, power: 4, toughness: 2 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::Pestermite, token: false, power: 4, toughness: 2 }),
    ]),
    ];
}
