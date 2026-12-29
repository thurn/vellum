// Generated from the card store by `just card header`: notes go below the end marker.
//! Nephilim Epochal {U/R}{R/G}{G/W}{W/B}
//! Legendary Creature — Elder Nephilim, 4/4
//!
//! When Nephilim Epochal enters, search your library for a Nephilim card, reveal it, put it into
//! your hand, then shuffle.
//! Nephilim you control get +1/+1 for each other Nephilim you control and can't be blocked by
//! monocolored creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NEPHILIM_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Nephilim),
    Filter::Whose(&Players::You),
]);

const OTHER_NEPHILIM: Amount = Amount::Count(&Objects::Other(&permanents(NEPHILIM_YOU_CONTROL)));

pub static CARD: CardDef = Printed::NephilimEpochal
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::Subtype(Subtype::Nephilim),
            Found::RevealToHand,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(NEPHILIM_YOU_CONTROL),
            condition: None,
            modifications: &[Modification::pt_by(
                &OTHER_NEPHILIM,
                &OTHER_NEPHILIM,
                PtSigns::Plus,
            )],
        }),
        Ability::rule_change(&blocked_by(
            permanents(NEPHILIM_YOU_CONTROL),
            BlockedBy::Matching(&Filter::ColorCount(1)),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
