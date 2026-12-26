// Generated from the card store by `just card header`: notes go below the end marker.
//! Journey to Eternity {1}{B}{G}
//! Legendary Enchantment — Aura
//!
//! Enchant creature you control
//! When enchanted creature dies, return it to the battlefield under your control, then return this
//! card to the battlefield transformed under your control.
//!
//! Atzal, Cave of Eternity
//! Legendary Land
//!
//! (Transforms from Journey to Eternity.)
//! {T}: Add one mana of any color.
//! {3}{B}{G}, {T}: Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JourneyToEternity,
    PrintedShape::JourneyToEternity,
    &[
        Printed::JourneyToEternity
            .abilities(&[
                Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                ))
                .effect(&sequence(&[
                    put_onto_battlefield(&onto_battlefield_under(
                        Objects::TriggeredOnIn(Zone::Graveyard),
                        you(),
                    )),
                    return_transformed_under(this_card_in_graveyard(), you()),
                ])),
            ])
            .wordings(&[Wording::of(1)
                .joined(&[Join::Then])
                .refers(&[(1, Reference::It)])]),
        Printed::AtzalCaveOfEternity.abilities(&[
            Ability::mana(Cost::TAP, ManaSet::any_color(1)),
            Ability::activated(Cost::of(mana("{3}{B}{G}"), &[CostPart::TAP]))
                .target(&TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    Filter::Owned(&Players::You),
                ])))
                .effect(&return_to_battlefield(target())),
        ]),
    ],
);
