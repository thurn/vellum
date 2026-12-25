// Generated from the card store by `just card header`: notes go below the end marker.
//! Landroval, Horizon Witness {4}{W}
//! Legendary Creature — Bird Noble, 3/4
//!
//! Flying
//! Whenever two or more creatures you control attack a player, target attacking creature without
//! flying gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, creature(), Declared::at_least(2).at_player());

pub static CARD: CardDef = Printed::LandrovalHorizonWitness
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TWO_ATTACK_A_PLAYER)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Attacking,
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ])))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
