// Generated from the card store by `just card header`: notes go below the end marker.
//! Nether Traitor {B}{B}
//! Creature — Spirit, 1/1
//!
//! Haste
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever another creature is put into your graveyard from the battlefield, you may pay {B}. If
//! you do, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread fbb8464812d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetherTraitor
    .keywords(Keywords::HASTE.union(Keywords::SHADOW))
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
        },
    )
    .in_graveyard()
    .effect(&sequence(&[
        may_pay(you(), mana("{B}")),
        if_then(if_you_do(), &return_to_battlefield(this())),
    ]))])
    .card();
