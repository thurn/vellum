// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudseeder {1}{U}
//! Creature — Faerie Spellshaper, 1/1
//!
//! Flying
//! {U}, {T}, Discard a card: Create a 1/1 blue Faerie creature token named Cloud Sprite. It has
//! flying and "This token can block only creatures with flying."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static CLOUD_SPRITE: CardDef = unprinted_token(
    "Cloud Sprite",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Faerie]),
    Colors::BLUE,
    Some((1, 1)),
)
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

pub static CARD: CardDef = Printed::Cloudseeder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &CLOUD_SPRITE, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&CLOUD_SPRITE]);
