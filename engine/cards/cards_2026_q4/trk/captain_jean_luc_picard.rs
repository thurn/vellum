// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Jean-Luc Picard {2}{W}
//! Legendary Creature — Human Officer, 2/3
//!
//! Other creatures you control get +1/+1.
//! Whenever you cast a creature or Spacecraft spell, create a 1/1 red Officer creature token.
//! Tap seven untapped Officers you control: Search your library for a Spacecraft card, put it onto
//! the battlefield with seven charge counters on it, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OFFICER: CardDef = Token::OfficerToken.card();
pub static CARD: CardDef = Printed::CaptainJeanLucPicard
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[creature(), yours()]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Spacecraft),
            ]),
        ))
        .effect(&create_tokens(you(), &OFFICER, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(
            Filter::All(&[Filter::Subtype(Subtype::Officer), yours()]),
            7,
        )]))
        .effect(&search(
            you(),
            Filter::Subtype(Subtype::Spacecraft),
            Found::OntoBattlefieldWithCounters {
                kind: CounterKind::Charge,
                count: 7,
            },
        )),
    ])
    .card()
    .creating(&[&OFFICER]);
