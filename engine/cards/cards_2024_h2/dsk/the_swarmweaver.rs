// Generated from the card store by `just card header`: notes go below the end marker.
//! The Swarmweaver {2}{B}{G}
//! Legendary Artifact Creature — Scarecrow, 2/3
//!
//! When The Swarmweaver enters, create two 1/1 black and green Insect creature tokens with flying.
//! Delirium — As long as there are four or more card types among cards in your graveyard, Insects
//! and Spiders you control get +1/+1 and have deathtouch.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Swarmweaver
static INSECT: CardDef = Token::InsectTokenBg.keywords(Keywords::FLYING).card();

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::TheSwarmweaver
    .abilities(&[
        when_enters(&create_tokens(you(), &INSECT, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Insect),
                    Filter::Subtype(Subtype::Spider),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(DELIRIUM),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card()
    .creating(&[&INSECT]);
