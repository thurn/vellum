// Generated from the card store by `just card header`: notes go below the end marker.
//! Worf, Defiant Commander {2}{R}{W}{B}
//! Legendary Creature — Klingon Warrior Officer, 3/4
//!
//! When Worf enters, create a 2/1 red Klingon Warrior creature token with haste.
//! Battlefront — Whenever you attack, exile the top X cards of your library, where X is the number
//! of opponents you attacked this turn. Until the end of your next turn, you may play those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Worf, Defiant Commander
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

const X: Amount = Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);

pub static CARD: CardDef = Printed::WorfDefiantCommander
    .abilities(&[
        when_enters(&create_tokens(you(), &KLINGON_WARRIOR, 1)),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            exile(top_of_library_amount(&you(), &X)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
