// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Vial {3}
//! Artifact
//!
//! {2}, {T}, Sacrifice a creature: Draw a card.
//! As long as you control a Cleric, this artifact has "Whenever a creature you control dies, each
//! opponent loses 1 life and you gain 1 life."
// End of the generated card header.
// Provisional (unread 93dac27a98d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RelicVial
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .effect(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Cleric),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .grants(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
