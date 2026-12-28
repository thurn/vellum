// Generated from the card store by `just card header`: notes go below the end marker.
//! Klaw, Master of Sound {2}{B}
//! Legendary Creature — Elemental Rogue Villain, 3/3
//!
//! Deathtouch
//! Whenever you play a card from exile, Klaw gains indestructible until end of turn.
//! Whenever Klaw deals combat damage to a player, look at the top card of that player's library,
//! then exile it face down. You may play it for as long as it remains exiled. Mana of any type can
//! be spent to cast a spell this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KlawMasterOfSound
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::plays_card(
            Players::You,
            ZoneSet::EXILE,
            Filter::Any,
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            dig_face_down(you(), &Players::ThatPlayer, 1, 1),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ])),
    ])
    .card();
