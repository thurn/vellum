// Generated from the card store by `just card header`: notes go below the end marker.
//! Slumbering Tora {3}
//! Artifact
//!
//! {2}, Discard a Spirit or Arcane card: This artifact becomes an X/X Cat artifact creature until
//! end of turn, where X is the discarded card's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostAction;

pub static CARD: CardDef = Printed::SlumberingTora
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::discard(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]))],
    ))
    .where_x()
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(
                &Amount::ManaValue(Objects::Paid(CostAction::Discard)),
                &Amount::ManaValue(Objects::Paid(CostAction::Discard)),
            ),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            Modification::SetSubtype(Subtype::Cat),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
