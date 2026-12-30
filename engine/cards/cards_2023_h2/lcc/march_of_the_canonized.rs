// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the Canonized {X}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, create X 1/1 white Vampire creature tokens with lifelink.
//! At the beginning of your upkeep, if your devotion to white and black is seven or greater, create
//! a 4/3 white and black Vampire Demon creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: March of the Canonized
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();
static VAMPIRE_DEMON: CardDef = Token::VampireDemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MarchOfTheCanonized
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &VAMPIRE,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::WHITE.union(Colors::BLACK),
                },
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&create_tokens(you(), &VAMPIRE_DEMON, 1)),
    ])
    .card()
    .creating(&[&VAMPIRE, &VAMPIRE_DEMON]);
