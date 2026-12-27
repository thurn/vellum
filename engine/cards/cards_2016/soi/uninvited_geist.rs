// Generated from the card store by `just card header`: notes go below the end marker.
//! Uninvited Geist {2}{U}
//! Creature — Spirit, 2/2
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! When this creature deals combat damage to a player, transform it.
//!
//! Unimpeded Trespasser
//! Creature — Spirit, 3/3
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::UninvitedGeist,
    PrintedShape::UninvitedGeist,
    &[
        Printed::UninvitedGeist
            .keywords(Keywords::SKULK)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&transform(this())),
            ]),
        Printed::UnimpededTrespasser.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })]),
    ],
);
