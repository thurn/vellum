// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcades Sabboth {2}{G}{G}{W}{W}{U}{U}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying
//! At the beginning of your upkeep, sacrifice Arcades Sabboth unless you pay {G}{W}{U}.
//! Each untapped creature you control gets +0/+2 as long as it's not attacking.
//! {W}: Arcades Sabboth gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ArcadesSabboth
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{W}{U}"))),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Not(&Filter::Tapped),
                    Filter::Not(&Filter::Attacking),
                ])),
                condition: None,
                modifications: &[Modification::ModifyPt(0, 2)],
            }),
            Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(0, 1)],
                Duration::EndOfTurn,
            )),
        ])
        .card();
