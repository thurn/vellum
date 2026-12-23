// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Theros {4}{W}{W}
//! Creature — Avatar, 6/6
//!
//! Vigilance
//! {4}{W}{W}: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.
//! {4}{W}{W}, Exile this card from your graveyard: Creatures you control get +2/+2 and gain first
//! strike and lifelink until end of turn.
// End of the generated card header.
// Phase draft dee13dd4b32a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulOfTheros
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{W}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK)),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{4}{W}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
