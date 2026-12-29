// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderwine Farewell {5}{U}{U}
//! Kindred Sorcery — Merfolk
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Return one or two target nonland permanents to their owners' hands. Then if you control a
//! Merfolk, create a 1/1 white and blue Merfolk creature token for each permanent returned to its
//! owner's hand this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wanderwine Farewell
static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::WanderwineFarewell
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .range(1, 2),
        )
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens_arriving(you(), &MERFOLK, Amount::ThatMany, Arrival::NONE),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&MERFOLK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
