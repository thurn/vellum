// Generated from the card store by `just card header`: notes go below the end marker.
//! Eivor, Wolf-Kissed {3}{R}{G}{W}
//! Legendary Creature — Human Assassin Warrior, 7/6
//!
//! Trample, haste
//! Whenever Eivor deals combat damage to a player, you mill that many cards. You may put a Saga
//! card and/or a land card from among them onto the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Saga card and/or a land card".
const SAGA_AND_LAND: Filter =
    Filter::AnyOf(&[Filter::Subtype(Subtype::Saga), Filter::Types(Types::LAND)]);

pub static CARD: CardDef = Printed::EivorWolfKissed
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Mill {
                player: you(),
                count: Amount::Carried,
            },
            choose_one_of_each(
                you(),
                Objects::Matching(&Objects::Those, SAGA_AND_LAND),
                Prompt::new(Purpose::Choose),
            ),
            return_to_battlefield(those()),
        ])),
    ])
    .card();
