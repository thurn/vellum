// Generated from the card store by `just card header`: notes go below the end marker.
//! Silas Renn, Seeker Adept {1}{U}{B}
//! Legendary Artifact Creature — Human, 2/2
//!
//! Deathtouch
//! Whenever Silas Renn deals combat damage to a player, choose target artifact card in your
//! graveyard. You may cast that card this turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilasRennSeekerAdept
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                yours(),
            ])))
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN,
            )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
