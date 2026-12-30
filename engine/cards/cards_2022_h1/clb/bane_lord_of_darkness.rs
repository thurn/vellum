// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane, Lord of Darkness {1}{W}{U}{B}
//! Legendary Creature — God, 5/2
//!
//! As long as your life total is less than or equal to half your starting life total, Bane has
//! indestructible.
//! Whenever another nontoken creature you control dies, target opponent may have you draw a card.
//! If they don't, you may put a creature card with equal or lesser toughness from your hand onto
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever another nontoken creature you control dies".
const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);

/// "A creature card with equal or lesser toughness": than the creature that died had as it last
/// existed on the battlefield.
const NO_TOUGHER: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::Toughness,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Toughness(Objects::TriggeredOn)),
    ),
]);

pub static CARD: CardDef = Printed::BaneLordOfDarkness
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(vellum_card::phrases::IS_AT_MOST_HALF_LIFE),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&YOURS_DIES)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may(target_player(), &draw(you(), 1)),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        may_choose_hidden(
                            you(),
                            cards_in(Zone::Hand, &Players::You, NO_TOUGHER),
                            Prompt::new(Purpose::Look)
                                .most(1)
                                .places(Place::Battlefield, Place::None),
                        ),
                        put_onto_battlefield(&PutOnto {
                            objects: those(),
                            under: None,
                            tapped: false,
                            linked: false,
                            attacking: None,
                            attacking_if: None,
                            counters_if: None,
                            counters: &[],
                            changed: &[],
                        }),
                    ]),
                ),
            ])),
    ])
    .card();
