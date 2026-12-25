// Generated from the card store by `just card header`: notes go below the end marker.
//! Spit Flame {2}{R}
//! Instant
//!
//! Spit Flame deals 4 damage to target creature.
//! Whenever a Dragon you control enters, you may pay {R}. If you do, return this card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread a2a018319271, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SpitFlame
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{R}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
