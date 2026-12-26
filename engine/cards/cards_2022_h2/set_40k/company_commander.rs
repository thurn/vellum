// Generated from the card store by `just card header`: notes go below the end marker.
//! Company Commander {2}{W}{B}
//! Creature — Human Soldier, 2/4
//!
//! Command Section — When this creature enters, create a number of 1/1 white Soldier creature
//! tokens equal to the number of opponents you have.
//! Bring it Down! — Whenever this creature attacks, creatures you control gain deathtouch until end
//! of turn.
// End of the generated card header.
// Provisional (unread 605822bd5e98, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Company Commander
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::CompanyCommander
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .flavor_words(&[
        FlavorWord::new(0, "Command Section"),
        FlavorWord::new(1, "Bring it Down!"),
    ])
    .card()
    .creating(&[&SOLDIER]);
