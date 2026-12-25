// Generated from the card store by `just card header`: notes go below the end marker.
//! Abiding Grace {2}{W}
//! Enchantment
//!
//! At the beginning of your end step, choose one —
//! • You gain 1 life.
//! • Return target creature card with mana value 1 from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread b89b95570465, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbidingGrace
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(&gain_life(you(), 1), &[]),
                Mode::new(
                    &return_to_battlefield(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            mana_value_is(1),
                        ]),
                    )],
                ),
            ]),
        ),
    ])
    .card();
