// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Avenger {6}
//! Artifact Creature — Shapeshifter, 4/4
//!
//! {0}: This creature gets -1/-1 and gains your choice of banding, flying, first strike, or trample
//! until end of turn. (Any creatures with banding, and up to one without, can attack in a band.
//! Bands are blocked as a group. If any creatures with banding you control are blocking or being
//! blocked by a creature, you divide that creature's combat damage, not its controller, among any
//! of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasAvenger
    .abilities(&[
        Ability::activated(Cost::mana(mana("{0}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            modify_by_choice(
                this(),
                &[
                    Modification::AddKeywords(Keywords::BANDING),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
