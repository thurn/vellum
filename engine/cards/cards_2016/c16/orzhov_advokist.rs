// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Advokist {2}{W}
//! Creature — Human Advisor, 1/4
//!
//! At the beginning of your upkeep, each player may put two +1/+1 counters on a creature they
//! control. If a player does, creatures that player controls can't attack you or planeswalkers you
//! control until your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures that player controls can't attack you or planeswalkers you control", of each player
/// who controls a creature that got counters.
static CANT_ATTACK_YOU: RuleChange = RuleChange {
    players: Players::ControllerOf(Objects::Those),
    what: Governed::AttackYouOrYourPlaneswalkers(permanents(creature())),
    when: When::Never,
};

/// Each player chooses in turn order, and then all the counters are put at once (see CR 101.4).
pub static CARD: CardDef = Printed::OrzhovAdvokist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            for_each_player(
                each_player(),
                &may_choose(
                    that_player(),
                    permanents_controlled_by(&Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            add_counters(those(), CounterKind::PlusOne, 2),
            change_rule(&CANT_ATTACK_YOU, Duration::UntilYourNextTurn),
        ])),
    ])
    .card();
