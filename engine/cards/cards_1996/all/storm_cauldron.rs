// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Cauldron {5}
//! Artifact
//!
//! Each player may play an additional land during each of their turns.
//! Whenever a land is tapped for mana, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormCauldron
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::tapped_for_mana(
            vellum_card::Subject::A(Filter::Types(Types::LAND)),
            Players::EachPlayer,
        ))
        .effect(&return_to_hand(that_card())),
    ])
    .card();
