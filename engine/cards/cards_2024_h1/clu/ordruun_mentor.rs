// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordruun Mentor {2}{R/W}
//! Creature — Minotaur Soldier, 3/2
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Whenever you attack a player, target creature that's attacking that player gains first strike
//! until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOU_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player());

pub static CARD: CardDef = Printed::OrdruunMentor
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&YOU_ATTACK_A_PLAYER)
            .target(&TargetSpec::creature().attacking_that_player())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
