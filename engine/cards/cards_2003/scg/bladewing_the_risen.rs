// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladewing the Risen {3}{B}{B}{R}{R}
//! Legendary Creature — Zombie Dragon, 4/4
//!
//! Flying
//! When Bladewing enters, you may return target Dragon permanent card from your graveyard to the
//! battlefield.
//! {B}{R}: Dragon creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ebee11040ba9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladewingTheRisen
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may(you(), &return_to_battlefield(target()))),
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
