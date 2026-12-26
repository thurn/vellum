// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightfoot Rogue {1}{B}
//! Creature — Halfling Rogue, 2/1
//!
//! Sneak Attack — Whenever this creature attacks, roll a d20.
//! 1—9 | This creature gains deathtouch until end of turn.
//! 10—19 | It gets +1/+0 and gains deathtouch until end of turn.
//! 20 | It gets +3/+0 and gains first strike and deathtouch until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn until_end_of_turn(modifications: &'static [Modification]) -> Effect {
    modify(this(), modifications, Duration::EndOfTurn)
}

pub static CARD: CardDef = Printed::LightfootRogue
    .flavor_words(&[FlavorWord::new(0, "Sneak Attack")])
    .abilities(&[whenever_attacks(&Effect::roll_d(
        20,
        &[
            row(
                1,
                9,
                &[until_end_of_turn(&[Modification::AddKeywords(
                    Keywords::DEATHTOUCH,
                )])],
            ),
            row(
                10,
                19,
                &[until_end_of_turn(&[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ])],
            ),
            row(
                20,
                20,
                &[until_end_of_turn(&[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH)),
                ])],
            ),
        ],
    ))])
    .card();
