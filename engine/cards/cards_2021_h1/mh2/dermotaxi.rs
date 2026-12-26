// Generated from the card store by `just card header`: notes go below the end marker.
//! Dermotaxi {2}
//! Artifact — Vehicle, 0/0
//!
//! Imprint — As this Vehicle enters, exile a creature card from a graveyard.
//! Tap two untapped creatures you control: Until end of turn, this Vehicle becomes a copy of the
//! exiled card, except it's a Vehicle artifact in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ExceptIx;

pub static CARD: CardDef = Printed::Dermotaxi
    .abilities(&[
        Ability::replacing(&Replacement::exile_from_graveyard_as_enters(
            &Filter::Types(Types::CREATURE),
        ))
        .imprint(),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(
            Filter::Types(Types::CREATURE),
            2,
        )]))
        .effect(&Effect::BecomeCopy {
            objects: this(),
            of: Objects::ExiledWithThis,
            except: Some(ExceptIx::new(0)),
            duration: Duration::EndOfTurn,
        }),
    ])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Vehicle),
        CopyChange::AddCardTypes(Types::ARTIFACT),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
