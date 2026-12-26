// Generated from the card store by `just card header`: notes go below the end marker.
//! Folio of Fancies {1}{U}
//! Artifact — Book
//!
//! Players have no maximum hand size.
//! {X}{X}, {T}: Each player draws X cards.
//! {2}{U}, {T}: Each opponent mills cards equal to the number of cards in their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::FolioOfFancies
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{X}{X}"), &[CostPart::TAP])).effect(&Effect::Draw {
            player: each_player(),
            count: Amount::X,
        }),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&for_each_player(
            Players::EachOpponent,
            &Effect::Mill {
                player: that_player(),
                count: Amount::Count(&hand_of(&Players::ThatPlayer)),
            },
        )),
    ])
    .card();
