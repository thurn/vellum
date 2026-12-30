// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbris, Fear Manifest {3}{U}{B}
//! Legendary Creature — Nightmare Horror, 1/1
//!
//! Umbris gets +1/+1 for each card your opponents own in exile.
//! Whenever Umbris or another Nightmare or Horror you control enters, target opponent exiles cards
//! from the top of their library until they exile a land card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const EXILED_FROM_OPPONENTS: Amount = Amount::Count(&Objects::All {
    zone: Zone::Exile,
    filter: Filter::Owned(&Players::EachOpponent),
});
const NIGHTMARE_OR_HORROR: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Nightmare),
        Filter::Subtype(Subtype::Horror),
    ]),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::UmbrisFearManifest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &EXILED_FROM_OPPONENTS,
                &EXILED_FROM_OPPONENTS,
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Enters, Subject::ThisOr(NIGHTMARE_OR_HORROR)) },
        )
        .target(&TargetSpec::opponent())
        .effect(&Effect::ExileUntil {
            player: target_player(),
            matching: ExileMatch::Card {
                filter: Filter::Types(Types::LAND),
                below: None,
            },
            when_found: &sequence(&[]),
        }),
    ])
    .card();
