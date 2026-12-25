// Generated from the card store by `just card header`: notes go below the end marker.
//! Drivnod, Carnage Dominus {3}{B}{B}
//! Legendary Creature — Phyrexian Horror, 8/3
//!
//! If a creature dying causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
//! {B/P}{B/P}, Exile three creature cards from your graveyard: Put an indestructible counter on
//! Drivnod. ({B/P} can be paid with either {B} or 2 life.)
// End of the generated card header.
// Provisional (unread f66ceb4a074e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrivnodCarnageDominus
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::CreatureDying,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(
            mana("{B/P}{B/P}"),
            &[CostPart::exile(
                3,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&add_counters(this(), CounterKind::Indestructible, 1)),
    ])
    .card();
