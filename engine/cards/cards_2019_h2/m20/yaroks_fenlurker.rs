// Generated from the card store by `just card header`: notes go below the end marker.
//! Yarok's Fenlurker {B}{B}
//! Creature — Horror, 1/1
//!
//! When this creature enters, each opponent exiles a card from their hand.
//! {2}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YaroksFenlurker
    .abilities(&[
        when_enters(&for_each_player(
            Players::EachOpponent,
            &sequence(&[
                choose(
                    that_player(),
                    hand_of(&that_player()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ]),
        )),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
