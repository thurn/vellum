// Generated from the card store by `just card header`: notes go below the end marker.
//! Seluma, Light of Aysen {4}{W}
//! Legendary Creature — Angel Warrior, 4/4
//!
//! Rulebreaker — A deck with this commander can have Angel cards of any color identity and any
//! basic land cards.
//! Flying
//! Whenever Seluma deals combat damage to a player, return target Angel creature card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelumaLightOfAysen
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::SubtypeAndBasicLands(Subtype::Angel),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Angel),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
