// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkspitter {2}{R}
//! Creature — Elemental Spellshaper, 1/3
//!
//! {R}, {T}, Discard a card: Create a 3/1 red Elemental creature token named Spark Elemental. It
//! has trample, haste, and "At the beginning of the end step, sacrifice this token."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPARK_ELEMENTAL: CardDef = unprinted_token(
    "Spark Elemental",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Elemental]),
    Colors::RED,
    Some((3, 1)),
)
.keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
.abilities(&[
    Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
        .effect(&sacrifice(this())),
])
.card();

pub static CARD: CardDef = Printed::Sparkspitter
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &SPARK_ELEMENTAL, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SPARK_ELEMENTAL]);
