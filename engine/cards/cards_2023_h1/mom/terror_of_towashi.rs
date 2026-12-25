// Generated from the card store by `just card header`: notes go below the end marker.
//! Terror of Towashi {2}{B}{B}
//! Creature — Phyrexian Ogre, 4/3
//!
//! Deathtouch
//! Whenever this creature attacks, you may pay {3}{B}. When you do, return target creature card
//! from your graveyard to the battlefield. It's a Phyrexian in addition to its other types.
// End of the generated card header.
// Provisional (unread 6baf3b0a21ed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TerrorOfTowashi
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{3}{B}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                changed: &[Modification::AddSubtype(Subtype::Phyrexian)],
                ..onto_battlefield(target())
            })),
    ])
    .card();
