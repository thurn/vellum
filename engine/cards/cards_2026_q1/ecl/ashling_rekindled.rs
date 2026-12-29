// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling, Rekindled {1}{R}
//! Legendary Creature — Elemental Sorcerer, 1/3
//!
//! Whenever this creature enters or transforms into Ashling, Rekindled, you may discard a card. If
//! you do, draw a card.
//! At the beginning of your first main phase, you may pay {U}. If you do, transform Ashling.
//!
//! Ashling, Rimebound
//! Legendary Creature — Elemental Wizard, 1/3
//!
//! Whenever this creature transforms into Ashling, Rimebound and at the beginning of your first
//! main phase, add two mana of any one color. Spend this mana only to cast spells with mana value 4
//! or greater.
//! At the beginning of your first main phase, you may pay {R}. If you do, transform Ashling.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MANA_VALUE_FOUR_OR_MORE: ManaRestriction = ManaRestriction {
    cast: mana_value_at_least(4),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

static ADD_TWO_FOR_FOUR_OR_MORE: Effect =
    add_restricted_mana_of_one_color(you(), Amount::Fixed(2), &MANA_VALUE_FOUR_OR_MORE);

pub static CARD: CardDef =
    card_with_shape(
        Card::AshlingRekindled,
        PrintedShape::AshlingRekindled,
        &[
            Printed::AshlingRekindled
                .abilities(&[
                    Ability::triggered(&Trigger::of(
                        TriggerEvent::EntersOrTransformsInto,
                        vellum_card::Subject::This,
                    ))
                    .effect(&sequence(&[
                        may(you(), &discard(you(), 1)),
                        if_then(Condition::Did, &draw(you(), 1)),
                    ])),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{U}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[
                    Wording::of(0).refers(&[(1, Reference::Name)]),
                    Wording::of(1).refers(&[(1, Reference::Name)]),
                ]),
            Printed::AshlingRimebound
                .abilities(&[
                    Ability::triggered(&Trigger::of(
                        TriggerEvent::Transforms,
                        vellum_card::Subject::This,
                    ))
                    .effect(&ADD_TWO_FOR_FOUR_OR_MORE),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&ADD_TWO_FOR_FOUR_OR_MORE)
                        .in_paragraph_before(),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{R}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[
                    Wording::of(0).refers(&[(1, Reference::Name)]),
                    Wording::of(1).refers(&[(1, Reference::Name)]),
                ]),
        ],
    );

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
