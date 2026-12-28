// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Pack {1}{R}{G}{W}{U}
//! Legendary Creature — Human Hero, 4/4
//!
//! Flying, vigilance, trample, haste
//! Whenever Power Pack deals combat damage to a player, exile target instant or sorcery card from
//! your graveyard chosen at random. At the beginning of your next upkeep, you may cast that card
//! without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerPack
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::graveyard_card(Filter::All(&[instant_or_sorcery(), yours()]))
                    .at_random(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
            &may_cast_on(
                you(),
                carried_object(),
                &const { CastTerms::FREE.exiled_instead() },
            ),
        ),
    ])
    .card();
