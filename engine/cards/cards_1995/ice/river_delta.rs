// Generated from the card store by `just card header`: notes go below the end marker.
//! River Delta
//! Land
//!
//! This land doesn't untap during your untap step if it has a depletion counter on it.
//! At the beginning of your upkeep, remove a depletion counter from this land.
//! {T}: Add {U} or {B}. Put a depletion counter on this land.
// End of the generated card header.
// Provisional (unread e14383a96968, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverDelta
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::Depletion),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&remove_counters(this(), CounterKind::Depletion, 1)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0110,
                        amount: 1,
                    },
                ),
                add_counters(this(), CounterKind::Depletion, 1),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
