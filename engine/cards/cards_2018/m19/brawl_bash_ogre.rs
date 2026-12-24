// Generated from the card store by `just card header`: notes go below the end marker.
//! Brawl-Bash Ogre {2}{B}{R}
//! Creature — Ogre Warrior, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, you may sacrifice another creature. If you do, this creature
//! gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 5e19d96ca39c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrawlBashOgre
    .keywords(Keywords::MENACE)
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
        ),
        if_then(
            Condition::Did,
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ]))])
    .card();
