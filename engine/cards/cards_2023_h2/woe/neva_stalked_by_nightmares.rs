// Generated from the card store by `just card header`: notes go below the end marker.
//! Neva, Stalked by Nightmares {2}{W}{B}
//! Legendary Creature — Human Noble, 2/2
//!
//! Menace
//! When Neva enters, return target creature or enchantment card from your graveyard to your hand.
//! Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1
//! counter on Neva, then scry 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NevaStalkedByNightmares
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ])),
    ])
    .card();
