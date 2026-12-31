// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet Master {U}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, return that card to its owner's hand. If that card is returned to
//! its owner's hand this way, you may pay {U}{U}{U}. If you do, return this card to its owner's
//! hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuppetMaster
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            return_to_hand(that_card()),
            if_then(
                if_you_do(),
                &sequence(&[
                    may_pay(you(), mana("{U}{U}{U}")),
                    if_then(
                        if_you_do(),
                        &return_to_hand(Objects::ThisIn(Zone::Graveyard)),
                    ),
                ]),
            ),
        ])),
    ])
    .card();
