// Generated from the card store by `just card header`: notes go below the end marker.
//! Showdown of the Skalds {2}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile the top four cards of your library. Until the end of your next turn, you may play
//! those cards.
//! II, III — Whenever you cast a spell this turn, put a +1/+1 counter on target creature you
//! control.
// End of the generated card header.
// Provisional (unread 5497652b6104, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShowdownOfTheSkalds
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            exile(top_of_library(&you(), 4)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::chapters::<2, 3>().effect(&grant_trigger(2)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any).until(Duration::EndOfTurn))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
