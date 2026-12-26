// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Trapfinder {1}{U}
//! Creature — Human Rogue, 2/1
//!
//! This creature can't be blocked if you had another Cleric, Rogue, Warrior, or Wizard enter the
//! battlefield under your control this turn.
//! At the beginning of combat on your turn, if you have a full party, creatures you control gain
//! "Whenever this creature deals combat damage to a player, draw a card" until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_PARTY_ROLE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Cleric),
    Filter::Subtype(Subtype::Rogue),
    Filter::Subtype(Subtype::Warrior),
    Filter::Subtype(Subtype::Wizard),
]);

static ANOTHER_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &A_PARTY_ROLE,
    another: true,
};

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::NimbleTrapfinder
    .abilities(&[
        Ability::rule_change(&UNBLOCKABLE).only_if(&ANOTHER_ENTERED),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Party(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
