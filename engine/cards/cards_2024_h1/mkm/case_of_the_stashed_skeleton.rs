// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Stashed Skeleton {1}{B}
//! Enchantment — Case
//!
//! When this Case enters, create a 2/1 black Skeleton creature token and suspect it. (It has menace
//! and can't block.)
//! To solve — You control no suspected Skeletons. (If unsolved, solve at the beginning of your end
//! step.)
//! Solved — {1}{B}, Sacrifice this Case: Search your library for a card, put it into your hand,
//! then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Case of the Stashed Skeleton
static SKELETON: CardDef = Token::SkeletonToken.card();

const SUSPECTED_SKELETONS: Objects = permanents(Filter::All(&[
    Filter::Suspected,
    Filter::Subtype(Subtype::Skeleton),
    yours(),
]));

pub static CARD: CardDef = Printed::CaseOfTheStashedSkeleton
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &SKELETON, 1),
            Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                those(),
            ))),
        ])),
        Ability::to_solve(&Condition::Compare(
            Amount::Count(&SUSPECTED_SKELETONS),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .solved()
            .as_a_sorcery()
            .effect(&search(you(), Filter::Any, Found::ItToHand)),
    ])
    .card()
    .creating(&[&SKELETON]);
