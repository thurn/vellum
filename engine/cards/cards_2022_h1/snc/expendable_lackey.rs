// Generated from the card store by `just card header`: notes go below the end marker.
//! Expendable Lackey {U}
//! Creature — Human Citizen, 1/1
//!
//! {1}{U}, Exile this card from your graveyard: Create a 1/1 blue Fish creature token with "This
//! token can't be blocked." Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread fc1583592637, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Expendable Lackey
static FISH: CardDef = Token::FishToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::ExpendableLackey
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &FISH, 1))])
    .card()
    .creating(&[&FISH]);
