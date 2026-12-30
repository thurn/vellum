// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumph of Saint Katherine {4}{W}
//! Creature — Human Warrior, 5/5
//!
//! Lifelink
//! Praesidium Protectiva — When this creature is put into your graveyard from the battlefield,
//! exile it and the top six cards of your library in a face-down pile. If you do, shuffle that pile
//! and put it back on top of your library.
//! Miracle {1}{W} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphOfSaintKatherine
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
        )
        .effect(&Effect::Keyword(&KeywordEffect::ShuffleIntoTop {
            card: Objects::TriggeredOnIn(Zone::Graveyard),
            count: Amount::Fixed(6),
        })),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{1}{W}"))])
    .flavor_words(&[FlavorWord::new(0, "Praesidium Protectiva")])
    .card();
