// Generated from the card store by `just card header`: notes go below the end marker.
//! Altaïr Ibn-La'Ahad {R}{W}{B}
//! Legendary Creature — Human Assassin, 3/3
//!
//! First strike
//! Whenever Altaïr attacks, exile up to one target Assassin creature card from your graveyard with
//! a memory counter on it. Then for each creature card you own in exile with a memory counter on
//! it, create a tapped and attacking token that's a copy of it. Exile those tokens at end of
//! combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature card you own in exile with a memory counter on it": every one, whichever ability put
/// the counter there.
const REMEMBERED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        creature(),
        Filter::Owned(&Players::You),
        with_counter(CounterKind::Memory),
    ]),
};

pub static CARD: CardDef = Printed::AltairIbnLaahad
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Subtype(Subtype::Assassin), yours()]),
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Memory, 1),
                create_copies_arriving(
                    you(),
                    REMEMBERED,
                    Amount::Fixed(1),
                    None,
                    &const { Arrival::attacking(Players::EachOpponent) },
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&exile(Objects::Carried)),
    ])
    .card();
