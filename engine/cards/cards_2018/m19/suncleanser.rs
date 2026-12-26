// Generated from the card store by `just card header`: notes go below the end marker.
//! Suncleanser {1}{W}
//! Creature — Human Cleric, 1/4
//!
//! When this creature enters, choose one —
//! • Remove all counters from target creature. It can't have counters put on it for as long as this
//! creature remains on the battlefield.
//! • Target opponent loses all counters. That player can't get counters for as long as this
//! creature remains on the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHILE_IT_REMAINS: Duration = Duration::WhileSource(SourceBound::REMAINS);

static NO_COUNTERS_ON_IT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: target(),
        rule: PermanentRule::CantGetAnyCounters,
    },
    when: When::AsUsual,
};

static NO_COUNTERS_FOR_THEM: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::GetAnyCounters,
    when: When::Never,
};

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            remove_all_counters(target()),
            change_rule(&NO_COUNTERS_ON_IT, WHILE_IT_REMAINS),
        ]),
        &[TargetSpec::creature()],
    ),
    Mode::new(
        &sequence(&[
            lose_all_counters(target_player()),
            change_rule(&NO_COUNTERS_FOR_THEM, WHILE_IT_REMAINS),
        ]),
        &[TargetSpec::opponent()],
    ),
]);

pub static CARD: CardDef = Printed::Suncleanser
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();
