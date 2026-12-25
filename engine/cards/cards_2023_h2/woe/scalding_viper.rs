// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalding Viper {1}{R}
//! Creature — Elemental Snake, 2/1
//!
//! Whenever an opponent casts a spell with mana value 3 or less, this creature deals 1 damage to
//! that player.
//!
//! Steam Clean {1}{U}
//! Sorcery — Adventure
//!
//! Return target nonland permanent to its owner's hand. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Provisional (unread baf877f29bcc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ScaldingViper,
    PrintedShape::ScaldingViper,
    &[
        Printed::ScaldingViper.abilities(&[Ability::triggered(
            &const { Trigger::casts(Players::EachOpponent, mana_value_at_most(3)) },
        )
        .effect(&deal_damage_to(that_player(), 1))]),
        Printed::SteamClean.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
