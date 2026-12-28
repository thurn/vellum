// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Machinist {4}{R}
//! Creature — Goblin, 0/5
//!
//! {2}{R}: Reveal cards from the top of your library until you reveal a nonland card. This creature
//! gets +X/+0 until end of turn, where X is that card's mana value. Put the revealed cards on the
//! bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::ManaValue(Objects::LastOfThose);

pub static CARD: CardDef = Printed::GoblinMachinist
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&sequence(&[
            reveal_until(you(), nonland()),
            modify(
                this(),
                &[Modification::ModifyPtBy {
                    power: &X,
                    toughness: &Amount::Fixed(0),
                    signs: PtSigns::Plus,
                }],
                Duration::EndOfTurn,
            ),
            put_into_library(
                Objects::RevealedBy(&Players::You),
                LibraryPosition::BottomAnyOrder,
            ),
        ])),
    ])
    .card();
