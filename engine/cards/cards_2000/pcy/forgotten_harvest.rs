// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Harvest {1}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may exile a land card from your graveyard. If you do, put a
//! +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenHarvest
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exile(those()),
                ]),
                if_then(
                    Condition::Did,
                    &add_counters(target(), CounterKind::PlusOne, 1),
                ),
            ])),
    ])
    .card();
