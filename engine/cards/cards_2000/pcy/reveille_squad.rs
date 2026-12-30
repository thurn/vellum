// Generated from the card store by `just card header`: notes go below the end marker.
//! Reveille Squad {2}{W}{W}
//! Creature — Human Rebel, 3/3
//!
//! Whenever one or more creatures attack you, if this creature is untapped, you may untap all
//! creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReveilleSquad
    .abilities(&[Ability::triggered(
        &const { Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you()) },
    )
    .only_if(&Condition::Not(&Condition::Is(this(), Filter::Tapped)))
    .effect(&may(
        you(),
        &Effect::Untap(permanents(creature_you_control())),
    ))])
    .card();
