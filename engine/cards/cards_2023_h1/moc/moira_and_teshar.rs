// Generated from the card store by `just card header`: notes go below the end marker.
//! Moira and Teshar {3}{W}{B}
//! Legendary Creature — Phyrexian Spirit Bird, 4/5
//!
//! Flying
//! Whenever you cast a historic spell, return target nonland permanent card from your graveyard to
//! the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would
//! leave the battlefield, exile it instead of putting it anywhere else. (Artifacts, legendaries,
//! and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoiraAndTeshar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                nonland(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
                exile_instead_if_it_leaves(those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOIRA: &str = Card::MoiraAndTeshar;
    const MOX: &str = Card::MoxAmber;
    const BEAR: &str = Prop::GreenCreature;
    const COUNTER: &str = Prop::Instant;
    const UNSUMMON: &str = Prop::Removal;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a countered historic spell still returns the card, which leaves to exile",
    )
    .interaction(&[MOX])
    .hand(P0, &[MOX])
    .hand(P1, &[COUNTER, UNSUMMON])
    .battlefield(P0, &[MOIRA])
    .battlefield(
        P1,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .graveyard(P0, &[BEAR])
    .actions(&[
        ME.casts(MOX),
        THEM.casts(COUNTER),
        Resolve,
        ME.has(Zone::Graveyard, MOX, 1),
        Resolve,
        ME.controls(BEAR, 1),
        ME.passes(),
        THEM.casts(UNSUMMON),
        THEM.targets(BEAR),
        ME.has(Zone::Exile, BEAR, 1),
        ME.has(Zone::Hand, BEAR, 0),
    ])];
}
