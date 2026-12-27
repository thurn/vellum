// Generated from the card store by `just card header`: notes go below the end marker.
//! River's Grasp {3}{U/B}
//! Sorcery
//!
//! If {U} was spent to cast this spell, return up to one target creature to its owner's hand. If
//! {B} was spent to cast this spell, target player reveals their hand, you choose a nonland card
//! from it, then that player discards that card. (Do both if {U}{B} was spent.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiversGrasp
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, creature()),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            if_then(Condition::SpentMana(mana("{U}")), &return_to_hand(target())),
            if_then(
                Condition::SpentMana(mana("{B}")),
                &sequence(&[
                    reveal(hand_of(&nth_target_player(1))),
                    choose(
                        you(),
                        cards_in(Zone::Hand, &nth_target_player(1), nonland()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    discard_cards(those()),
                ]),
            ),
        ]))])
    .card();
