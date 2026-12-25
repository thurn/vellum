// Generated from the card store by `just card header`: notes go below the end marker.
//! Death-Priest of Myrkul {2}{B}{B}
//! Creature — Tiefling Cleric, 2/2
//!
//! Skeletons, Vampires, and Zombies you control get +1/+1.
//! At the beginning of your end step, if a creature died this turn, you may pay {1}. If you do,
//! create a 1/1 black Skeleton creature token.
// End of the generated card header.
// Provisional (unread cc063e08a6b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Death-Priest of Myrkul
static SKELETON: CardDef = Token::SkeletonToken.card();

pub static CARD: CardDef = Printed::DeathPriestOfMyrkul
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Skeleton),
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Subtype(Subtype::Zombie),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &create_tokens(you(), &SKELETON, 1)),
            ])),
    ])
    .card()
    .creating(&[&SKELETON]);
