// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashad, the Lone Cyberman {1}{U}{B}{R}
//! Legendary Artifact Creature — Cyberman, 3/3
//!
//! The first nonlegendary artifact spell you cast each turn has casualty 2. (As you cast it, you
//! may sacrifice a creature with power 2 or greater. When you do, copy it. A copy of an artifact
//! spell becomes a token.)
//! Whenever you sacrifice another creature, put a +1/+1 counter on Ashad.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshadTheLoneCyberman
    .abilities(&[
        Ability::rule_change(&RuleChange::first_spell_has_casualty(
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ]),
            2,
        )),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASHAD: &str = Card::AshadTheLoneCyberman;
    const BEARS: &str = Prop::GreenCreature;
    const THOPTER: &str = Prop::ColorlessCreature;
    const MOX: &str = Card::MoxAmber;

    /// `P0` casts the artifact creature and sacrifices the Bears for its casualty.
    const PAYS_CASUALTY: Action = Action::Cast {
        player: P0,
        card: THOPTER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the first nonlegendary artifact spell is copied for a sacrificed creature")
            .battlefield(P0, &[ASHAD, BEARS])
            .hand(P0, &[THOPTER, THOPTER])
            .actions(&[
                PAYS_CASUALTY,
                ME.picks(BEARS),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.chooses(DecisionKind::TriggerOrder, ASHAD),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.controls(THOPTER, 2),
                ME.counters(ASHAD, CounterKind::PlusOne, 1),
                // The second artifact spell of the turn has no casualty.
                ME.casts(THOPTER),
                stack(1),
                Resolve,
                ME.controls(THOPTER, 3),
                ME.controls(ASHAD, 1),
            ]),
        Scenario::new("a legendary artifact spell is not the first nonlegendary one")
            .interaction(&[MOX])
            .battlefield(P0, &[ASHAD, BEARS])
            .hand(P0, &[MOX, THOPTER])
            .actions(&[
                ME.casts(MOX),
                stack(1),
                Resolve,
                PAYS_CASUALTY,
                ME.picks(BEARS),
                ME.chooses(DecisionKind::TriggerOrder, ASHAD),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.controls(THOPTER, 2),
                ME.counters(ASHAD, CounterKind::PlusOne, 1),
            ]),
    ];
}
