// Generated from the card store by `just card header`: notes go below the end marker.
//! Minion Reflector {5}
//! Artifact
//!
//! Whenever a nontoken creature you control enters, you may pay {2}. If you do, create a token
//! that's a copy of that creature, except it has haste and "At the beginning of the end step,
//! sacrifice this permanent."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a nontoken creature you control enters".
const NONTOKEN_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MinionReflector
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .abilities(&[
        Ability::triggered(&NONTOKEN_CREATURE_ENTERS).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &create_copy_except(you(), Objects::TriggeredOn, ExceptIx::new(0)),
            ),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
