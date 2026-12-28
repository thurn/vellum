// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimescale Dragon {5}{R}{R}
//! Snow Creature — Dragon, 5/5
//!
//! Flying
//! {2}{S}: Tap target creature and put an ice counter on it. ({S} can be paid with one mana from a
//! snow source.)
//! Creatures with ice counters on them don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimescaleDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{S}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Ice, 1),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                creature(),
                Filter::WithCounter(Some(CounterKind::Ice)),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
