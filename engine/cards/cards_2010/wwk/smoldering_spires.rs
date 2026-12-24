// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Spires
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature can't block this turn.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 215476bd6c07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingSpires
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();
