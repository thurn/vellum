// Generated from the card store by `just card header`: notes go below the end marker.
//! Lita, Mechanical Engineer {2}{W}
//! Legendary Artifact Creature — Artificer, 3/3
//!
//! Vigilance
//! At the beginning of your end step, untap each other artifact creature you control.
//! {3}{W}, {T}: Create a 5/5 colorless Vehicle artifact token named Zeppelin with flying and crew
//! 3. (It has "Tap any number of creatures you control with total power 3 or more: This token
//! becomes an artifact creature until end of turn.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZEPPELIN: CardDef = unprinted_token(
    "Zeppelin",
    Supertypes::NONE,
    Types::ARTIFACT,
    Subtypes::of(&[Subtype::Vehicle]),
    Colors::NONE,
    Some((5, 5)),
)
.keywords(Keywords::FLYING)
.abilities(&[Ability::crew(3)])
.card();

pub static CARD: CardDef = Printed::LitaMechanicalEngineer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )),
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ZEPPELIN,
            1,
        )),
    ])
    .card()
    .creating(&[&ZEPPELIN]);
