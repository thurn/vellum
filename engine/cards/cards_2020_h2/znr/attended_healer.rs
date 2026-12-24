// Generated from the card store by `just card header`: notes go below the end marker.
//! Attended Healer {3}{W}
//! Creature — Kor Cleric, 2/3
//!
//! Whenever you gain life for the first time each turn, create a 1/1 white Cat creature token.
//! {2}{W}: Another target Cleric gains lifelink until end of turn.
// End of the generated card header.

use crate::prelude::*;

static CAT: CardDef = Token::CatTokenW11.card();

pub static CARD: CardDef = Printed::AttendedHealer
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .first_time_each_turn()
            .effect(&create_tokens(you(), &CAT, 1)),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::permanent(Filter::Subtype(Subtype::Cleric)).other())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&CAT]);
