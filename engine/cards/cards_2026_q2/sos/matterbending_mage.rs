// Generated from the card store by `just card header`: notes go below the end marker.
//! Matterbending Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, return up to one other target creature to its owner's hand.
//! Whenever you cast a spell with {X} in its mana cost, this creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread cf7492d4f10b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatterbendingMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::triggered(&const { Trigger::casts(Players::You, Filter::ManaCostHasX) }).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
