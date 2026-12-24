// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Forebear {2}{B}
//! Creature — Vampire, 3/1
//!
//! Flying
//! This creature can't block.
//! Whenever this creature deals combat damage to a player, create a Blood token.
//! {B}, Sacrifice two Blood tokens: Return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 45ebca521f88, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::FalkenrathForebear
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &BLOOD,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_n(
                Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]),
                2,
            )],
        ))
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .card()
    .creating(&[&BLOOD]);
