// Generated from the card store by `just card header`: notes go below the end marker.
//! Comet Crawler {2}{B}
//! Creature — Insect Horror, 2/3
//!
//! Lifelink
//! Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this
//! creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CometCrawler
    .keywords(Keywords::LIFELINK)
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(you(), Filter::Types(Types::CREATURE.union(Types::ARTIFACT))),
        ),
        if_then(
            if_you_do(),
            &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        ),
    ]))])
    .card();
