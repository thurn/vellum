// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Heelcutter {3}{R}
//! Creature — Goblin Berserker, 3/2
//!
//! Whenever this creature attacks, target creature can't block this turn.
//! Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread ff9f9646a75e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinHeelcutter
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{2}{R}"))])
    .card();
