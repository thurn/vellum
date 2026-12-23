// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabaroo Troop {3}{W}{W}
//! Creature — Rabbit Kangaroo, 3/5
//!
//! Landfall — Whenever a land you control enters, this creature gains flying until end of turn and
//! you gain 1 life.
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabarooTroop
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 1),
        ]))
        .landfall(),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();
