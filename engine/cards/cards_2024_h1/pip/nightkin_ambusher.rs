// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightkin Ambusher {2}{U}{B}
//! Creature — Mutant Warrior, 4/4
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this creature enters, target player gets four rad counters.
//! This creature can't be blocked as long as defending player has a rad counter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightkinAmbusher
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&add_player_counters(target_player(), CounterKind::Rad, 4)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::PlayerCounters(Players::DefendingPlayer, CounterKind::Rad),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
