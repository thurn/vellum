// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightreaper Thallid {1}{B}
//! Creature — Fungus, 2/2
//!
//! {3}{G/P}: Transform this creature. Activate only as a sorcery. ({G/P} can be paid with either
//! {G} or 2 life.)
//!
//! Blightsower Thallid
//! Creature — Phyrexian Fungus, 3/3
//!
//! When this creature transforms into Blightsower Thallid or dies, create a 1/1 green Phyrexian
//! Saproling creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Blightreaper Thallid // Blightsower Thallid
static PHYREXIAN_SAPROLING: CardDef = Token::PhyrexianSaprolingToken.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &PHYREXIAN_SAPROLING, 1);

pub static CARD: CardDef = card_with_shape(
    Card::BlightreaperThallid,
    PrintedShape::BlightreaperThallid,
    &[
        Printed::BlightreaperThallid.abilities(&[Ability::activated(Cost::mana(mana("{G/P}{3}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::BlightsowerThallid
            .abilities(&[
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Transforms,
                    vellum_card::Subject::This,
                ))
                .effect(&JOINED_EFFECT_1),
                Ability::triggered(&Trigger::DIES)
                    .effect(&JOINED_EFFECT_1)
                    .in_paragraph_before(),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])]),
    ],
)
.creating(&[&PHYREXIAN_SAPROLING]);
