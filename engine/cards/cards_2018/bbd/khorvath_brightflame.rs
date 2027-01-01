// Generated from the card store by `just card header`: notes go below the end marker.
//! Khorvath Brightflame {5}{R}
//! Legendary Creature — Dragon, 3/4
//!
//! Partner with Sylvia Brightspear (When this creature enters, target player may put Sylvia into
//! their hand from their library, then shuffle.)
//! Flying, haste
//! Knights your team controls have flying and haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhorvathBrightflame
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Sylvia Brightspear")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Sylvia Brightspear"),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                your_teams(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::HASTE),
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
