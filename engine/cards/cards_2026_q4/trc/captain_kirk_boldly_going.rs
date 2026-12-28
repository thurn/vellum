// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Kirk, Boldly Going {1}{G}{W}{U}
//! Legendary Creature — Human Officer, 3/4
//!
//! Vigilance
//! Spacecraft creatures you control get +3/+3.
//! Whenever Captain Kirk enters or attacks, search your library and/or graveyard for a basic land
//! card or a card named Starship Enterprise, reveal it, and put it into your hand. If you search
//! your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::CaptainKirkBoldlyGoing
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spacecraft),
                creature(),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::AnyOf(&[
                Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
                Filter::Named("Starship Enterprise"),
            ]),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
