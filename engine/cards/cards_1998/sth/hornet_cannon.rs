// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Cannon {4}
//! Artifact
//!
//! {3}, {T}: Create a 1/1 colorless Insect artifact creature token with flying and haste named
//! Hornet. Destroy it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hornet Cannon
static HORNET: CardDef = Token::Hornet
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::HornetCannon
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            create_tokens(you(), &HORNET, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&HORNET]);
