// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismantle {2}{R}
//! Sorcery
//!
//! Destroy target artifact. If that artifact had counters on it, put that many +1/+1 counters or
//! charge counters on an artifact you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_ARTIFACTS: Objects =
    permanents_controlled_by(&Players::You, Filter::Types(Types::ARTIFACT));

pub static CARD: CardDef = Printed::Dismantle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::PutChosenCounterKind {
                    objects: &YOUR_ARTIFACTS,
                    kinds: &[CounterKind::PlusOne, CounterKind::Charge],
                    count: &Amount::AllCounters(&target()),
                },
            )),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Artifact))])])
    .card();
