// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaves from the Vine {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Mill three cards, then create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! II — Put a +1/+1 counter on each of up to two target creatures you control.
//! III — Draw a card if there's a creature or Lesson card in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::LeavesFromTheVine
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[mill(you(), 3), create_tokens(you(), &FOOD, 1)])),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[creature(), yours()]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::chapter(3).effect(&if_then(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Lesson)]),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &draw(you(), 1),
        )),
    ])
    .card()
    .creating(&[&FOOD]);
