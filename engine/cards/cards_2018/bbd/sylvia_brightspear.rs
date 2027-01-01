// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvia Brightspear {2}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! Partner with Khorvath Brightflame (When this creature enters, target player may put Khorvath
//! into their hand from their library, then shuffle.)
//! Double strike
//! Dragons your team controls have double strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylviaBrightspear
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Khorvath Brightflame")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Khorvath Brightflame"),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                your_teams(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
