// Generated from the card store by `just card header`: notes go below the end marker.
//! Varina, Lich Queen {1}{W}{U}{B}
//! Legendary Creature — Zombie Wizard, 4/4
//!
//! Whenever you attack with one or more Zombies, draw that many cards, then discard that many
//! cards. You gain that much life.
//! {2}, Exile two cards from your graveyard: Create a tapped 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIES_ATTACK: Trigger = Trigger::attack_with(
    Players::You,
    Filter::Subtype(Subtype::Zombie),
    Declared::at_least(1),
);
// Token printings as made by: Varina, Lich Queen
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::VarinaLichQueen
    .abilities(&[
        Ability::triggered(&ZOMBIES_ATTACK).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
            Effect::Discard {
                player: you(),
                count: Amount::Carried,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
        ])),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::exile(2, Zone::Graveyard, Filter::Any)],
        ))
        .effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
