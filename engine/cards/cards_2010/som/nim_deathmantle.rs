// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Deathmantle {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2, has intimidate, and is a black Zombie. (A creature with intimidate
//! can't be blocked except by artifact creatures and/or creatures that share a color with it.)
//! Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {4}.
//! If you do, return that card to the battlefield and attach this Equipment to it.
//! Equip {4}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        Filter::Owned(&Players::You),
    ])),
);
pub static CARD: CardDef = Printed::NimDeathmantle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::INTIMIDATE),
                Modification::SetColors(Colors::BLACK),
                Modification::SetSubtype(Subtype::Zombie),
            ],
        }),
        Ability::triggered(&YOURS_DIES).effect(&sequence(&[
            may_pay(you(), mana("{4}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    return_to_battlefield(that_card_from_your_graveyard()),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::equip(mana("{4}")),
    ])
    .card();
