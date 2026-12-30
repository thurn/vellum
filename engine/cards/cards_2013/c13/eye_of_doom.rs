// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Doom {4}
//! Artifact
//!
//! When this artifact enters, each player chooses a nonland permanent and puts a doom counter on
//! it.
//! {2}, {T}, Sacrifice this artifact: Destroy each permanent with a doom counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfDoom
    .abilities(&[
        when_enters(&for_each_player(
            each_player(),
            &sequence(&[
                choose(
                    that_player(),
                    permanents(Filter::Not(&Filter::Types(Types::LAND))),
                    Prompt::new(Purpose::PutCounterOn).most(1),
                ),
                add_counters(those(), CounterKind::Doom, 1),
            ]),
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&destroy(permanents(with_counter(CounterKind::Doom)))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
