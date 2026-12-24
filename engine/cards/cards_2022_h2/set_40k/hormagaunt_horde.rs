// Generated from the card store by `just card header`: notes go below the end marker.
//! Hormagaunt Horde {X}{G}
//! Creature — Tyranid, 1/1
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Endless Swarm — Whenever a land you control enters, you may pay {2}{G}. If you do, return this
//! card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread e0aaf1ddfc01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HormagauntHorde
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{G}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(2, "Endless Swarm")])
    .card();
