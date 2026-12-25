// Generated from the card store by `just card header`: notes go below the end marker.
//! Nael, Avizoa Aeronaut {2}{G}{U}
//! Legendary Creature — Elf Scout, 2/4
//!
//! Flying
//! Domain — Whenever Nael deals combat damage to a player, look at the top X cards of your library,
//! where X is the number of basic land types among lands you control. Put up to one of them on top
//! of your library and the rest on the bottom in a random order. Then if there are five basic land
//! types among lands you control, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOMAIN: Amount = Amount::Distinct(
    Quality::BasicLandType,
    &permanents(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::NaelAvizoaAeronaut
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .effect(&sequence(&[
                dig_up_to_top(
                    you(),
                    DOMAIN,
                    Taken::None,
                    1,
                    LibraryRest::Bottom(LibraryOrder::Random),
                ),
                if_then(
                    Condition::Compare(DOMAIN, Comparison::AtLeast, Amount::Fixed(5)),
                    &draw(you(), 1),
                ),
            ]))
            .domain(),
    ])
    .card();
