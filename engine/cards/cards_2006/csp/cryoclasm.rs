// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryoclasm {2}{R}
//! Sorcery
//!
//! Destroy target Plains or Island. Cryoclasm deals 3 damage to that land's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cryoclasm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Subtype(Subtype::Island),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            deal_damage_to(controller_of(target()), 3),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .card();
