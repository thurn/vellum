// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Fae Court {3}{U}{U}
//! Sorcery
//!
//! Draw three cards. Create a 1/1 blue Faerie creature token with flying and "This token can block
//! only creatures with flying."
// End of the generated card header.
// Provisional (unread acc1f5698655, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Into the Fae Court
static FAERIE: CardDef = Token::FaerieToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::IntoTheFaeCourt
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        create_tokens(you(), &FAERIE, 1),
    ]))])
    .card()
    .creating(&[&FAERIE]);
