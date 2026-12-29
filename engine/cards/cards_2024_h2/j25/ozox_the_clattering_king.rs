// Generated from the card store by `just card header`: notes go below the end marker.
//! Ozox, the Clattering King {2}{B}
//! Legendary Creature — Skeleton Noble, 3/2
//!
//! Ozox can't block.
//! When Ozox dies, create Jumblebones, a legendary 2/1 black Skeleton creature token with
//! "Jumblebones can't block" and "When Jumblebones leaves the battlefield, return target card named
//! Ozox, the Clattering King from your graveyard to your hand."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JUMBLEBONES: CardDef = unprinted_token(
    "Jumblebones",
    Supertypes::LEGENDARY,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Skeleton]),
    Colors::BLACK,
    Some((2, 1)),
)
.abilities(&[
    Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    }),
    Ability::triggered(&Trigger::LEAVES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Named("Ozox, the Clattering King"),
                Filter::Owned(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target())),
])
.wordings(&[
    Wording::of(0).refers(&[(0, Reference::Name)]),
    Wording::of(1).refers(&[(1, Reference::Name)]),
])
.card();

pub static CARD: CardDef = Printed::OzoxTheClatteringKing
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &JUMBLEBONES, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card()
    .creating(&[&JUMBLEBONES]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
