// Generated from the card store by `just card header`: notes go below the end marker.
//! Squad Commander {3}{W}
//! Creature — Kor Warrior, 3/3
//!
//! When this creature enters, create a 1/1 white Kor Warrior creature token for each creature in
//! your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
//! At the beginning of combat on your turn, if you have a full party, creatures you control get
//! +1/+0 and gain indestructible until end of turn.
// End of the generated card header.
// Provisional (unread b91bceb211b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Squad Commander
static KOR_WARRIOR: CardDef = Token::KorWarriorToken.card();

pub static CARD: CardDef = Printed::SquadCommander
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &KOR_WARRIOR,
            Amount::Party(Players::You),
            Arrival::NONE,
        )),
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
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&KOR_WARRIOR]);
