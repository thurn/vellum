// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancer's Stockpile {1}{B}
//! Enchantment
//!
//! {1}{B}, Discard a creature card: Draw a card. If the discarded card was a Zombie card, create a
//! tapped 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecromancersStockpile
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::discard(creature())])).effect(
            &sequence(&[
                draw(you(), 1),
                if_then(
                    Condition::Is(
                        Objects::Paid(CostAction::Discard),
                        Filter::Subtype(Subtype::Zombie),
                    ),
                    &create_tapped_tokens(you(), &ZOMBIE, 1),
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&ZOMBIE]);
static ZOMBIE: CardDef = Token::ZombieToken.card();
