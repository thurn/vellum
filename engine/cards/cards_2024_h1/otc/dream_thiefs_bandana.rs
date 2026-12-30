// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream-Thief's Bandana {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, look at the top card of their
//! library, then exile it face down. For as long as it remains exiled, you may play it, and mana of
//! any type can be spent to cast that spell.
//! Equip {1}
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Equipped creature deals combat damage to a player".
static EQUIPPED_HITS: Trigger =
    Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player);

pub static CARD: CardDef = Printed::DreamThiefsBandana
    .abilities(&[
        Ability::triggered(&EQUIPPED_HITS).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::ThatPlayer, 1)),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: those(),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ])),
        Ability::equip(mana("{1}")),
    ])
    .card();
