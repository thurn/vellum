// Generated from the card store by `just card header`: notes go below the end marker.
//! Roshan, Hidden Magister {3}{B}
//! Legendary Creature — Human Assassin, 4/4
//!
//! Other creatures you control are Assassins in addition to their other types. The same is true for
//! creature spells you control and creature cards you own that aren't on the battlefield.
//! Face-down creatures you control have menace.
//! Whenever a permanent you control is turned face up, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoshanHiddenMagister
    .abilities(&[
        // Roshan is already an Assassin, so "other" changes nothing for it.
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[creature(), yours()])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Assassin)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours(), Filter::FaceDown])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::TurnedFaceUp,
            vellum_card::Subject::A(Filter::Whose(&Players::You)),
        ))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();
