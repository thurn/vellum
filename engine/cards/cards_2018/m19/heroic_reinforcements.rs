// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Reinforcements {2}{R}{W}
//! Sorcery
//!
//! Create two 1/1 white Soldier creature tokens. Until end of turn, creatures you control get +1/+1
//! and gain haste. (They can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread f785dc1ae7fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Heroic Reinforcements
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::HeroicReinforcements
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SOLDIER, 2),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&SOLDIER]);
