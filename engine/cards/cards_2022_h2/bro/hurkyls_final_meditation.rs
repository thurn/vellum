// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurkyl's Final Meditation {4}{U}{U}{U}
//! Instant
//!
//! During turns other than yours, this spell costs {3} more to cast.
//! Return all nonland permanents to their owners' hands. End the turn. (Exile all spells and
//! abilities from the stack, including this card. The player whose turn it is discards down to
//! their maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurkylsFinalMeditation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::More(3),
        ))
        .only_if(&Condition::Not(&Condition::TurnOf(Players::You)))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[
            return_to_hand(permanents(Filter::Not(&Filter::Types(Types::LAND)))),
            end_turn(),
        ])),
    ])
    .card();
