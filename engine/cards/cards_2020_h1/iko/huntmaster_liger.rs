// Generated from the card store by `just card header`: notes go below the end marker.
//! Huntmaster Liger {3}{W}
//! Creature — Cat, 3/4
//!
//! Mutate {2}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Whenever this creature mutates, other creatures you control get +X/+X until end of turn, where X
//! is the number of times this creature has mutated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of times this creature has mutated.
const MUTATIONS: Amount = Amount::TimesMutated(Objects::This);

pub static CARD: CardDef = Printed::HuntmasterLiger
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .where_x()
            .effect(&modify(
                Objects::Other(&permanents(creature_you_control())),
                &[Modification::plus_pt_by(&MUTATIONS, &MUTATIONS)],
                Duration::EndOfTurn,
            )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{W}"), 1)])
    .card();
