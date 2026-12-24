// Generated from the card store by `just card header`: notes go below the end marker.
//! Ongoing Investigation {1}{U}
//! Enchantment
//!
//! Whenever one or more creatures you control deal combat damage to a player, investigate. (Create
//! a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! {1}{G}, Exile a creature card from your graveyard: Investigate. You gain 2 life.
// End of the generated card header.
// Provisional (unread 93b6acee168e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::OngoingInvestigation
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&investigate()),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&sequence(&[investigate(), gain_life(you(), 2)])),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
