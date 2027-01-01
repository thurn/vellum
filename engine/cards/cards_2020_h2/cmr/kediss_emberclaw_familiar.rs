// Generated from the card store by `just card header`: notes go below the end marker.
//! Kediss, Emberclaw Familiar {1}{R}
//! Legendary Creature — Elemental Lizard, 1/1
//!
//! Whenever a commander you control deals combat damage to an opponent, it deals that much damage
//! to each other opponent.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "A commander you control deals combat damage to an opponent".
const COMMANDER_HITS: Trigger = Trigger::deals_damage(
    Subject::A(Filter::All(&[Filter::Commander, yours()])),
    Dealing::Combat,
    DealtTo::Player,
)
.whose(Players::EachOpponent);

/// The opponents other than the one dealt combat damage.
const OTHER_OPPONENTS: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::KedissEmberclawFamiliar
    .abilities(&[
        Ability::triggered(&COMMANDER_HITS).effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: Objects::TriggeredOn,
                to: &Recipients::Players(OTHER_OPPONENTS),
                amount: Amount::Carried,
            },
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
