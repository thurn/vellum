// Generated from the card store by `just card header`: notes go below the end marker.
//! Elena, Turk Recruit {2}{W}
//! Legendary Creature — Human Assassin, 1/4
//!
//! When Elena enters, return target non-Assassin historic card from your graveyard to your hand.
//! (Artifacts, legendaries, and Sagas are historic.)
//! Whenever you cast a historic spell, put a +1/+1 counter on Elena.
// End of the generated card header.
// Provisional (unread 43f52ed57a42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ElenaTurkRecruit
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Not(&Filter::Subtype(Subtype::Assassin)),
                        Filter::Whose(&Players::You),
                        Filter::Historic,
                    ]),
                ))
                .effect(&return_to_hand(target())),
            Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
