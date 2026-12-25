// Generated from the card store by `just card header`: notes go below the end marker.
//! King Darien XLVIII {1}{G}{W}
//! Legendary Creature — Human Soldier, 2/3
//!
//! Other creatures you control get +1/+1.
//! {3}{G}{W}: Put a +1/+1 counter on King Darien and create a 1/1 white Soldier creature token.
//! Sacrifice King Darien: Creature tokens you control gain hexproof and indestructible until end of
//! turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: King Darien XLVIII
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::KingDarienXlviii
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{3}{G}{W}"))).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &SOLDIER, 1),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&SOLDIER]);
