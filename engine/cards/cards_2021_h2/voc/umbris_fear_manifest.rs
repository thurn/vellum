// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbris, Fear Manifest {3}{U}{B}
//! Legendary Creature — Nightmare Horror, 1/1
//!
//! Umbris gets +1/+1 for each card your opponents own in exile.
//! Whenever Umbris or another Nightmare or Horror you control enters, target opponent exiles cards
//! from the top of their library until they exile a land card.
// End of the generated card header.

use crate::prelude::*;

const THEIR_EXILED: Amount = Amount::Count(&cards_in(
    Zone::Exile,
    &Players::EachOpponent,
    Filter::Any,
));

pub static CARD: CardDef = Printed::UmbrisFearManifest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &THEIR_EXILED,
                &THEIR_EXILED,
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::ThisOr(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Nightmare),
                            Filter::Subtype(Subtype::Horror),
                        ]),
                        Filter::Whose(&Players::You),
                    ])),
                )
            },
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
