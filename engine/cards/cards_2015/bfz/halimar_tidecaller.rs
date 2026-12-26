// Generated from the card store by `just card header`: notes go below the end marker.
//! Halimar Tidecaller {2}{U}
//! Creature — Human Wizard Ally, 2/3
//!
//! When this creature enters, you may return target card with awaken from your graveyard to your
//! hand.
//! Land creatures you control have flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HalimarTidecaller
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::HasAwaken, Filter::Owned(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
