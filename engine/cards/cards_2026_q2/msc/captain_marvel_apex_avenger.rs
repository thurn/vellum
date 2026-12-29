// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Marvel, Apex Avenger {5}{R}{W}
//! Legendary Creature — Human Kree Hero, 4/4
//!
//! Flying, double strike, indestructible
//! Whenever you put one or more counters on another creature, if it's not a Kree, you may put the
//! same number and kind of counters on Captain Marvel.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainMarvelApexAvenger
    .keywords(
        Keywords::DOUBLE_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::INDESTRUCTIBLE),
    )
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(
                None,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
            .batched()
        },
    )
    .only_if(&Condition::Not(&Condition::Is(
        Objects::TriggeredOn,
        Filter::Subtype(Subtype::Kree),
    )))
    .effect(&may(you(), &put_triggered_counters(this())))])
    .card();
