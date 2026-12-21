// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquatic Incursion {3}{U}
//! Enchantment
//!
//! When this enchantment enters, create two 1/1 blue Merfolk creature tokens with hexproof. (They
//! can't be the targets of spells or abilities your opponents control.)
//! {3}{U}: Target Merfolk can't be blocked this turn.
// End of the generated card header.
// Phase draft 78b5ae09e6c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Aquatic Incursion
static MERFOLK: CardDef = Token::MerfolkToken.keywords(Keywords::HEXPROOF).card();

pub static CARD: CardDef = Printed::AquaticIncursion
    .abilities(&[
        when_enters(&create_tokens(you(), &MERFOLK, 2)),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Merfolk),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&MERFOLK]);
