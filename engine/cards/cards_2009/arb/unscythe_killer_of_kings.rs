// Generated from the card store by `just card header`: notes go below the end marker.
//! Unscythe, Killer of Kings {U}{B}{B}{R}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +3/+3 and has first strike.
//! Whenever a creature dealt damage by equipped creature this turn dies, you may exile that card.
//! If you do, create a 2/2 black Zombie creature token.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ZOMBIE: CardDef = Token::ZombieToken.card();

const DAMAGED_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DEALT_DAMAGE_BY_HOST,
    ])),
);

pub static CARD: CardDef = Printed::UnscytheKillerOfKings
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::triggered(&DAMAGED_DIES).effect(&sequence(&[
            may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
            if_then(if_you_do(), &create_tokens(you(), &ZOMBIE, 1)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&ZOMBIE]);
