// Generated from the card store by `just card header`: notes go below the end marker.
//! Gríma, Saruman's Footman {2}{U}{B}
//! Legendary Creature — Human Advisor, 1/4
//!
//! Gríma can't be blocked.
//! Whenever Gríma deals combat damage to a player, that player exiles cards from the top of their
//! library until they exile an instant or sorcery card. You may cast that card without paying its
//! mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom of
//! their library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimaSarumansFootman
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::ExileUntil {
                player: that_player(),
                matching: ExileMatch::Card {
                    filter: Filter::AnyOf(&[
                        Filter::Types(Types::INSTANT),
                        Filter::Types(Types::SORCERY),
                    ]),
                    below: None,
                },
                when_found: &may_cast_free(you(), those()),
            },
            put_into_library(those(), LibraryPosition::BottomRandom),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::StopThen])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
