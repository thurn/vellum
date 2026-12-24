// Generated from the card store by `just card header`: notes go below the end marker.
//! Springjack Knight {2}{W}
//! Creature — Kithkin Knight, 2/1
//!
//! Whenever this creature attacks, clash with an opponent. If you win, target creature gains double
//! strike until end of turn. (Each clashing player reveals the top card of their library, then puts
//! that card on their choice of the top or bottom. A player wins if their card had a greater mana
//! value.)
// End of the generated card header.
// Provisional (unread b4aeef4ba611, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringjackKnight
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
