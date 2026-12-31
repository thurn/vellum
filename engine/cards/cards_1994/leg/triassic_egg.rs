// Generated from the card store by `just card header`: notes go below the end marker.
//! Triassic Egg {4}
//! Artifact
//!
//! {3}, {T}: Put a hatchling counter on this artifact.
//! Sacrifice this artifact: Choose one. Activate only if there are two or more hatchling counters
//! on this artifact.
//! • You may put a creature card from your hand onto the battlefield.
//! • Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriassicEgg
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Hatchling,
            1,
        )),
        Ability::activated_modal(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            &Modal::choose_one(&[
                Mode::new(
                    &sequence(&[
                        may_choose_hidden(
                            you(),
                            cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                            Prompt::new(Purpose::Look)
                                .most(1)
                                .places(Place::Battlefield, Place::None),
                        ),
                        put_onto_battlefield(&onto_battlefield(those())),
                    ]),
                    &[],
                ),
                Mode::new(
                    &return_to_battlefield(target()),
                    &[TargetSpec::graveyard_card(Filter::All(&[
                        creature(),
                        yours(),
                    ]))],
                ),
            ]),
        )
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Hatchling),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
