// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Foliage {2}{G}{G}
//! Enchantment
//!
//! Whenever a creature attacks you, it loses flanking until end of turn.
//! Whenever a creature without flying attacks you, this enchantment deals 1 damage to it.
// End of the generated card header.
// Provisional (unread 9aaae43f581e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ])),
)
.attacking(Players::You);

pub static CARD: CardDef = Printed::BarbedFoliage
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .attacking(Players::You)
            },
        )
        .effect(&modify(
            that_card(),
            &[Modification::LoseKeywords(Keywords::FLANKING)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Permanents(that_card()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
