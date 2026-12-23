// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of the Nyxborn {1}{R}{W}
//! Enchantment Creature — Human Soldier, 2/2
//!
//! When this creature enters, create a 1/1 white Human Soldier creature token.
//! Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end
//! of turn.
// End of the generated card header.
// Phase draft 0e4d58a27411: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hero of the Nyxborn
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::HeroOfTheNyxborn
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::triggered(&Trigger::casts(Players::You, targets_this())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
