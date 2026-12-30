// Generated from the card store by `just card header`: notes go below the end marker.
//! Donal, Herald of Wings {2}{U}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Whenever you cast a nonlegendary creature spell with flying, you may copy it, except the copy is
//! a 1/1 Spirit in addition to its other types. Do this only once each turn. (The copy becomes a
//! token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::DonalHeraldOfWings
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .do_only_once_each_turn()
        .effect(&may(
            you(),
            &copy_spell_except_keeping_targets(Objects::TriggeredOn, ExceptIx::new(0)),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddSubtype(Subtype::Spirit),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DONAL: &str = Card::DonalHeraldOfWings;
    const DRAKE: &str = Card::WindDrake;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Donal copies a flying creature spell as a 1/1 Spirit, once each turn")
            .interaction(&[DRAKE])
            .battlefield(
                P0,
                &[
                    DONAL,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[DRAKE, DRAKE])
            .actions(&[
                ME.casts(DRAKE),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                ME.controls(DRAKE, 2),
                ME.token_pt(DRAKE, 1, 1),
                ME.has_subtype(DRAKE, Subtype::Spirit, true),
                ME.casts(DRAKE),
                stack(1),
                Resolve,
                ME.controls(DRAKE, 3),
            ]),
        Scenario::new("Donal may copy again after declining")
            .interaction(&[DRAKE])
            .battlefield(
                P0,
                &[
                    DONAL,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[DRAKE, DRAKE])
            .actions(&[
                ME.casts(DRAKE),
                Resolve,
                ME.no(),
                Resolve,
                ME.casts(DRAKE),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                ME.controls(DRAKE, 3),
            ]),
    ];
}
