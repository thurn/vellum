// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Statue {4}
//! Artifact
//!
//! {2}: This artifact becomes a 3/6 Golem artifact creature until end of combat. Activate only
//! during combat.
// End of the generated card header.
// Provisional (unread c9553cf67c72, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeStatue
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .only_if(&Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        })
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(6)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Golem),
            ],
            Duration::EndOfCombat,
        ))])
    .card();
