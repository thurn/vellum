// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Amulet {1}{R}
//! Artifact
//!
//! When this artifact enters, you get {E}{E} (two energy counters).
//! Whenever you cast a spell from anywhere other than your hand, this artifact deals 1 damage to
//! each opponent.
//! {T}, Pay {E}{E}: Exile the top card of your library. You may play it until you exile another
//! card with this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableAmulet
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::casts_outside_hand(Players::You, Filter::Any))
            .effect(&deal_damage_to(each_opponent(), 1)),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 2)],
        ))
        .effect(&sequence(&[
            exile_linked(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilAnotherExiledWithThis,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
