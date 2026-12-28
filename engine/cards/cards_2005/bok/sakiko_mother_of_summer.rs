// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakiko, Mother of Summer {4}{G}{G}
//! Legendary Creature — Snake Shaman, 3/3
//!
//! Whenever a creature you control deals combat damage to a player, add that much {G}. Until end of
//! turn, you don't lose this mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SakikoMotherOfSummer
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), yours()])),
        Players::EachPlayer,
        true,
    ))
    .effect(&Effect::Mana(ManaGain::Kept {
        player: Players::You,
        color: ManaColor::Green,
        amount: Amount::Carried,
        until: Duration::EndOfTurn,
    }))])
    .card();
