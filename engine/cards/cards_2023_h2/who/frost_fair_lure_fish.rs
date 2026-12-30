// Generated from the card store by `just card header`: notes go below the end marker.
//! Frost Fair Lure Fish {5}{U}{R}
//! Creature — Fish, 7/7
//!
//! When this creature enters, create two 1/1 blue Fish creature tokens and create two tapped
//! Treasure tokens.
//! Fish you control have haste and can't be blocked by Humans.
//! Foretell {3}{U}{R}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Frost Fair Lure Fish
use crate::tokens::TREASURE;
static FISH: CardDef = Token::FishToken.card();

pub static CARD: CardDef = Printed::FrostFairLureFish
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &FISH, 2),
            create_tapped_tokens(you(), &TREASURE, 2),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Fish),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::rule_change(&blocked_by(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Fish),
                Filter::Whose(&Players::You),
            ])),
            BlockedBy::Matching(&Filter::Subtype(Subtype::Human)),
        )),
        Ability::foretell(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::Foretell(mana("{3}{U}{R}"))])
    .card()
    .creating(&[&FISH, &TREASURE]);
