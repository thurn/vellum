// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Lantern {B}
//! Artifact — Equipment
//!
//! Whenever a creature you control dies, put a +1/+1 counter on equipped creature.
//! Equip {1}
//!
//! Bind Spirit {1}{B}
//! Instant — Adventure
//!
//! Return target creature card from your graveyard to your hand. (Then exile this card. You may
//! cast the artifact later from exile.)
// End of the generated card header.
// Provisional (unread f37be66005b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::GhostLantern,
    PrintedShape::GhostLantern,
    &[
        Printed::GhostLantern.abilities(&[
            Ability::triggered(&TRIGGER_0).effect(&add_counters(
                Objects::AttachedTo,
                CounterKind::PlusOne,
                1,
            )),
            Ability::equip(mana("{1}")),
        ]),
        Printed::BindSpirit.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
