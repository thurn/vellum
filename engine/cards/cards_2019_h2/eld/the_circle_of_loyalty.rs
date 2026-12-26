// Generated from the card store by `just card header`: notes go below the end marker.
//! The Circle of Loyalty {4}{W}{W}
//! Legendary Artifact
//!
//! Affinity for Knights (This spell costs {1} less to cast for each Knight you control.)
//! Creatures you control get +1/+1.
//! Whenever you cast a legendary spell, create a 2/2 white Knight creature token with vigilance.
//! {3}{W}, {T}: Create a 2/2 white Knight creature token with vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Circle of Loyalty
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

/// "Affinity for Knights".
static AFFINITY_FOR_KNIGHTS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Knight),
        Filter::Whose(&Players::You),
    ]))));

pub static CARD: CardDef = Printed::TheCircleOfLoyalty
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_KNIGHTS),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Supertypes(Supertypes::LEGENDARY)) },
        )
        .effect(&create_tokens(you(), &KNIGHT, 1)),
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &KNIGHT,
            1,
        )),
    ])
    .card()
    .creating(&[&KNIGHT]);
