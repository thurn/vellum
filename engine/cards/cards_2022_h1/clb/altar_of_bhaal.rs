// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of Bhaal {1}{B}
//! Artifact
//!
//! {2}{B}, {T}, Exile a creature you control: Return target creature card from your graveyard to
//! the battlefield. Activate only as a sorcery.
//!
//! Bone Offering {2}{B}
//! Sorcery — Adventure
//!
//! Create a tapped 4/1 black Skeleton creature token with menace. (Then exile this card. You may
//! cast the artifact later from exile.)
// End of the generated card header.
// Phase draft c6d716af1d8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Altar of Bhaal // Bone Offering
static SKELETON: CardDef = Token::SkeletonToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = card_with_shape(
    Card::AltarOfBhaal,
    PrintedShape::AltarOfBhaal,
    &[
        Printed::AltarOfBhaal.abilities(&[Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[
                CostPart::TAP,
                CostPart::exile(
                    1,
                    Zone::Battlefield,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))]),
        Printed::BoneOffering.abilities(&[Ability::spell().effect(&create_tapped_tokens(
            you(),
            &SKELETON,
            1,
        ))]),
    ],
)
.creating(&[&SKELETON]);
