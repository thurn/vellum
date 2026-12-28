// Generated from the card store by `just card header`: notes go below the end marker.
//! Rev, Tithe Extractor {3}{B}
//! Legendary Creature — Human Rogue, 3/3
//!
//! Whenever you attack, target creature gains deathtouch until end of turn.
//! Whenever one or more creatures you control deal combat damage to a player, create a Treasure
//! token, then look at the top card of that player's library and exile it face down. You may cast
//! that card for as long as it remains exiled. (A Treasure token is an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RevTitheExtractor
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::combat_damage_batch(
            creature_you_control(),
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            create_tokens(you(), &TREASURE, 1),
            dig_face_down(you(), &Players::ThatPlayer, 1, 1),
            permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLAIN),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
