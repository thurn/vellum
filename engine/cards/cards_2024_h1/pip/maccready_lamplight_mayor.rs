// Generated from the card store by `just card header`: notes go below the end marker.
//! MacCready, Lamplight Mayor {W}{B}
//! Legendary Creature — Human Advisor, 1/3
//!
//! Whenever a creature you control with power 2 or less attacks, it gains skulk until end of turn.
//! (It can't be blocked by creatures with greater power.)
//! Whenever a creature with power 4 or greater attacks you, its controller loses 2 life and you
//! gain 2 life.
// End of the generated card header.
// Provisional (unread 0f876df8735b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        power_at_least(4),
    ])),
)
.attacking(Players::You);

pub static CARD: CardDef = Printed::MaccreadyLamplightMayor
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::SKULK)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_1)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(controller_of(that_card()), 2),
                gain_life(you(), 2),
            ])),
    ])
    .card();
