// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolted Awake {W}
//! Sorcery
//!
//! Choose up to one target artifact or creature card in your graveyard. You get {E}{E} (two energy
//! counters). Then you may pay an amount of {E} equal to that card's mana value. If you do, return
//! it from your graveyard to the battlefield.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoltedAwake
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                add_player_counters(you(), CounterKind::Energy, 2),
                // With no target there is no card whose mana value could be paid.
                if_then(
                    Condition::Is(target(), Filter::Any),
                    &sequence(&[
                        may_pay_cost(
                            you(),
                            Cost::part(&CostPart::PayCountersFor(
                                CounterKind::Energy,
                                &Amount::ManaValue(target()),
                            )),
                        ),
                        if_then(if_you_do(), &return_to_battlefield(target())),
                    ]),
                ),
            ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();
