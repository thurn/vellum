// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Yeti {2}{R}{R}
//! Snow Creature — Yeti, 3/3
//!
//! When this creature enters, if it's on the battlefield, it deals damage equal to its power to
//! target creature an opponent controls and that creature deals damage equal to its power to this
//! creature.
//! {2}{S}: Return this creature to its owner's hand. Activate only as a sorcery. ({S} can be paid
//! with one mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingYeti
    .abilities(&[
        when_enters(&mutual_damage(this(), target(), Stat::Power))
            .only_if(&Condition::OnBattlefield(Objects::This))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ]))),
        Ability::activated(Cost::mana(mana("{2}{S}")))
            .as_a_sorcery()
            .effect(&return_to_hand(this())),
    ])
    .card();
