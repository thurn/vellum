// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbris, Fear Manifest {3}{U}{B}
//! Legendary Creature — Nightmare Horror, 1/1
//!
//! Umbris gets +1/+1 for each card your opponents own in exile.
//! Whenever Umbris or another Nightmare or Horror you control enters, target opponent exiles cards
//! from the top of their library until they exile a land card.
// End of the generated card header.

use crate::prelude::*;

const THEIR_EXILED: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::InZone(Zone::Exile),
    Filter::Owned(&Players::EachOpponent),
])));

const NIGHTMARE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Nightmare),
            Filter::Subtype(Subtype::Horror),
        ]),
        Filter::Whose(&Players::You),
    ])),
);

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
        Ability::triggered(&NIGHTMARE_ENTERS)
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

    const UMBRIS: &str = Card::UmbrisFearManifest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("only the cards opponents own in exile count")
        .battlefield(P0, &[UMBRIS])
        .exile(P0, &[Prop::Vanilla])
        .exile(P1, &[Prop::Vanilla, Prop::Flier])
        .actions(&[ME.pt(UMBRIS, 3, 3)])];
}
