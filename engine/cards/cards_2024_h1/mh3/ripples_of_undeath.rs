// Generated from the card store by `just card header`: notes go below the end marker.
//! Ripples of Undeath {1}{B}
//! Enchantment
//!
//! At the beginning of your first main phase, mill three cards. Then you may pay {1} and 3 life. If
//! you do, put a card from among those cards into your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipplesOfUndeath
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                mill(you(), 3),
                may_pay_cost(you(), Cost::of(mana("{1}"), &[CostPart::Life(3)])),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        choose(you(), Objects::Milled, Prompt::new(Purpose::Choose).most(1)),
                        return_to_hand(those()),
                    ]),
                ),
            ]),
        ),
    ])
    .card();
