// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Devotee {2}{B}
//! Creature — Human Warlock, 2/3
//!
//! Zombies you control get +1/+0.
//! At the beginning of your end step, if a creature died this turn, you may pay {1}{B}. If you do,
//! create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread 19077053603d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Liliana's Devotee
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::LilianasDevotee
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{B}")),
                if_then(if_you_do(), &create_tokens(you(), &ZOMBIE, 1)),
            ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);
