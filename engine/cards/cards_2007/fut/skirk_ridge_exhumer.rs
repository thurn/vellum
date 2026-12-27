// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Ridge Exhumer {1}{B}
//! Creature — Zombie Spellshaper, 1/1
//!
//! {B}, {T}, Discard a card: Create a 1/1 black Zombie Goblin creature token named Festering
//! Goblin. It has "When this token dies, target creature gets -1/-1 until end of turn."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static FESTERING_GOBLIN: CardDef = unprinted_token(
    "Festering Goblin",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Zombie, Subtype::Goblin]),
    Colors::BLACK,
    Some((1, 1)),
)
.abilities(&[Ability::triggered(&Trigger::DIES)
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
.card();

pub static CARD: CardDef = Printed::SkirkRidgeExhumer
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &FESTERING_GOBLIN, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FESTERING_GOBLIN]);
