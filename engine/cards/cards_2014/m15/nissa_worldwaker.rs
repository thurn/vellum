// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Worldwaker {3}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 3
//!
//! +1: Target land you control becomes a 4/4 Elemental creature with trample. It's still a land.
//! +1: Untap up to four target Forests.
//! −7: Search your library for any number of basic land cards, put them onto the battlefield, then
//! shuffle. Those lands become 4/4 Elemental creatures with trample. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "4/4 Elemental creature with trample. It's still a land."
const ANIMATED: &[Modification] = &[
    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
    Modification::AddKeywords(Keywords::TRAMPLE),
    Modification::AddTypes(Types::CREATURE),
    Modification::AddSubtype(Subtype::Elemental),
];

pub static CARD: CardDef = Printed::NissaWorldwaker
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(target(), ANIMATED, Duration::Indefinite)),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to(
                4,
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Forest),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            Effect::Search {
                player: you(),
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(u8::MAX),
                found: Found::OntoBattlefield,
            },
            modify(those(), ANIMATED, Duration::Indefinite),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
