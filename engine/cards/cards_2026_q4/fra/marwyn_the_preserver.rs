// Generated from the card store by `just card header`: notes go below the end marker.
//! Marwyn, the Preserver {1}{G}
//! Legendary Creature — Elf Druid, 3/2
//!
//! Lands you control have hexproof. (They can't be the targets of spells or abilities your
//! opponents control.)
//! {2}: Return target land card from your graveyard to your hand.
// End of the generated card header.
// Phase draft ed7462723e30: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarwynThePreserver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
