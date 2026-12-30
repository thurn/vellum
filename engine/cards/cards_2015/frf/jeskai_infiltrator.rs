// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Infiltrator {2}{U}
//! Creature — Human Monk, 2/3
//!
//! This creature can't be blocked as long as you control no other creatures.
//! When this creature deals combat damage to a player, exile it and the top card of your library in
//! a face-down pile, shuffle that pile, then manifest those cards. (To manifest a card, put it onto
//! the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's
//! a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiInfiltrator
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Keyword(
            &KeywordEffect::FaceDown(FaceDownEffect::ManifestShuffled(Objects::And(
                &Objects::This,
                &top_of_library(&Players::You, 1),
            ))),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
