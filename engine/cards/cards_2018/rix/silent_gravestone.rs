// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Gravestone {1}
//! Artifact
//!
//! Cards in graveyards can't be the targets of spells or abilities.
//! {4}, {T}: Exile this artifact and all cards from all graveyards. Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentGravestone
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetGraveyardCards,
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(Objects::And(
                &this(),
                &Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Any,
                },
            )),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
