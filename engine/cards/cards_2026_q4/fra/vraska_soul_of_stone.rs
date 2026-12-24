// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Soul of Stone {U}{R}{W}
//! Legendary Creature — Gorgon Wizard, 3/3
//!
//! Artifact creatures you control have vigilance.
//! Whenever you cast a noncreature spell, create a 1/1 colorless Sculpture Treasure artifact
//! creature token with "{T}, Sacrifice this token: Add one mana of any color."
// End of the generated card header.
// Provisional (unread f531a478ca45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vraska, Soul of Stone
static SCULPTURE_TREASURE: CardDef = Token::SculptureTreasureToken
    .abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef =
    Printed::VraskaSoulOfStone
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
            }),
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &SCULPTURE_TREASURE, 1)),
        ])
        .card()
        .creating(&[&SCULPTURE_TREASURE]);
