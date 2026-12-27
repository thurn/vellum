// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrexial, the Risen Deep {3}{U}{U}{B}
//! Legendary Creature — Kraken, 5/8
//!
//! Islandwalk, swampwalk (This creature can't be blocked as long as defending player controls an
//! Island or a Swamp.)
//! Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery card
//! from that player's graveyard without paying its mana cost. If that spell would be put into a
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrexialTheRisenDeep
    .keywords(Keywords::ISLANDWALK.union(Keywords::SWAMPWALK))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(instant_or_sorcery()).that_player_controls())
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::FREE.exiled_instead() },
            )),
    ])
    .card();
