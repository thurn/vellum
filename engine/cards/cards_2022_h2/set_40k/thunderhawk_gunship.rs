// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderhawk Gunship {6}
//! Artifact — Vehicle, 6/6
//!
//! Flying
//! When this Vehicle enters, create two 2/2 white Astartes Warrior creature tokens with vigilance.
//! Whenever this Vehicle attacks, attacking creatures you control gain flying until end of turn.
//! Crew 2
// End of the generated card header.
// Provisional (unread f2a8320f4dc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thunderhawk Gunship
static ASTARTES_WARRIOR: CardDef = Token::AstartesWarriorTokenW
    .keywords(Keywords::VIGILANCE)
    .card();

pub static CARD: CardDef = Printed::ThunderhawkGunship
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &ASTARTES_WARRIOR, 2)),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);
