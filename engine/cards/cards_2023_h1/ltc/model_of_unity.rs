// Generated from the card store by `just card header`: notes go below the end marker.
//! Model of Unity {3}
//! Artifact
//!
//! Whenever players finish voting, you and each opponent who voted for a choice you voted for may
//! scry 2.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ModelOfUnity
    .abilities(&[
        Ability::triggered(&Trigger::voting_finished()).effect(&for_each_player(
            Players::YouAnd(&Players::VotingWithYou(true)),
            &may(that_player(), &scry(that_player(), 2)),
        )),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
