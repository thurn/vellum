// Generated from the card store by `just card header`: notes go below the end marker.
//! Afterlife Insurance {1}{W/B}
//! Instant
//!
//! Creatures you control gain afterlife 1 until end of turn. Draw a card. (When a creature with
//! afterlife 1 dies, create a 1/1 white and black Spirit creature token with flying.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenWb11.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 1);

pub static CARD: CardDef = Printed::AfterlifeInsurance
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature_you_control()),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .grants(&[Ability::afterlife(&SPIRITS)])
    .card()
    .creating(&[&SPIRIT]);
