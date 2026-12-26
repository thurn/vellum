// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's Oasis {W}{B}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, mill two cards. Then return a creature card with
//! lesser mana value than the creature that died from your graveyard to your hand.
//! {1}, Sacrifice this enchantment: You gain life equal to the greatest mana value among creatures
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "A creature card with lesser mana value than the creature that died from your graveyard".
const LESSER: Objects = cards_in(
    Zone::Graveyard,
    &you(),
    Filter::All(&[
        creature(),
        Filter::stat(
            Stat::ManaValue,
            Comparison::LessThan,
            StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
        ),
    ]),
);

const NONTOKEN_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::DeathsOasis
    .abilities(&[
        Ability::triggered(&NONTOKEN_DIES).effect(&sequence(&[
            mill(you(), 2),
            sequence(&[
                choose(
                    you(),
                    LESSER,
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Greatest(Stat::ManaValue, &permanents(creature_you_control())),
            },
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
