// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Phalanx {5}{W}{W}
//! Instant
//!
//! Create four 2/2 white Knight creature tokens with vigilance.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard,
//! creatures you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 78bd87216d8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gideon's Phalanx
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::GideonsPhalanx
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &KNIGHT, 4),
        if_then(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card()
    .creating(&[&KNIGHT]);
