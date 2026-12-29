// Generated from the card store by `just card header`: notes go below the end marker.
//! Tend the Sprigs {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Then if you control seven or more lands and/or Treefolk, create a 3/4 green Treefolk creature
//! token with reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tend the Sprigs
static TREEFOLK: CardDef = Token::TreefolkToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::TendTheSprigs
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &create_tokens(you(), &TREEFOLK, 1),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&TREEFOLK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
