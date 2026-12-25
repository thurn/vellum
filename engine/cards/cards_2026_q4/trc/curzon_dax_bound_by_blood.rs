// Generated from the card store by `just card header`: notes go below the end marker.
//! Curzon Dax, Bound by Blood {2}{R}{W}
//! Legendary Creature — Trill Warrior, 4/3
//!
//! Whenever another Klingon or Warrior you control dies, Curzon Dax deals 1 damage to each
//! opponent.
//! When Curzon Dax dies, you may put a creature card with mana value 3 or less from your hand onto
//! the battlefield.
// End of the generated card header.
// Provisional (unread 7c7d9cf87852, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Klingon),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::CurzonDaxBoundByBlood
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
