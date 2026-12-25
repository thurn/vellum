// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of the Enemy {3}{B}{B}{B}
//! Sorcery
//!
//! Exile all creature cards from target player's graveyard. You may cast spells from among those
//! cards for as long as they remain exiled, and mana of any type can be spent to cast them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowOfTheEnemy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(cards_in(Zone::Graveyard, &target_player(), creature())),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.any_mana(),
            ),
        ]))])
    .card();
