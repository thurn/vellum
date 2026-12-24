// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangblade Brigand {3}{R}
//! Creature — Human Werewolf, 3/4
//!
//! {1}{R}: This creature gets +1/+0 and gains first strike until end of turn.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Fangblade Eviscerator
//! Creature — Werewolf, 4/5
//!
//! {1}{R}: This creature gets +1/+0 and gains first strike until end of turn.
//! {4}{R}: Creatures you control get +2/+0 until end of turn.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread ba0b9e6e333d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FangbladeBrigand,
    PrintedShape::FangbladeBrigand,
    &[
        Printed::FangbladeBrigand.abilities(&[
            Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
            Ability::daybound(),
        ]),
        Printed::FangbladeEviscerator.abilities(&[
            Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
            Ability::activated(Cost::mana(mana("{4}{R}"))).effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
            Ability::nightbound(),
        ]),
    ],
);
