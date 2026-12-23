// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, Water Tribe's Hope {2}{W}{U}{U}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! Vigilance
//! When Katara enters, create a 1/1 white Ally creature token.
//! Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn. X
//! can't be 0. Activate only during your turn. (While paying a waterbend cost, you can tap your
//! artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::KataraWaterTribesHope
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&create_tokens(you(), &ALLY, 1)),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::waterbend_x()]))
            .x_not_zero()
            .during_your_turn()
            .effect(&modify(
                permanents(creature_you_control()),
                &[Modification::SetBasePt(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&ALLY]);
