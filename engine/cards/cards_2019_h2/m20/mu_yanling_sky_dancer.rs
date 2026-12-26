// Generated from the card store by `just card header`: notes go below the end marker.
//! Mu Yanling, Sky Dancer {1}{U}{U}
//! Legendary Planeswalker — Yanling, loyalty 2
//!
//! +2: Until your next turn, up to one target creature gets -2/-0 and loses flying.
//! −3: Create a 4/4 blue Elemental Bird creature token with flying.
//! −8: You get an emblem with "Islands you control have '{T}: Draw a card.'"
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mu Yanling, Sky Dancer
static ELEMENTAL_BIRD: CardDef = Token::ElementalBirdToken.keywords(Keywords::FLYING).card();
pub static EMBLEM: CardDef = card(
    "Mu Yanling, Sky Dancer Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Island),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])],
);

pub static CARD: CardDef = Printed::MuYanlingSkyDancer
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(-2, 0),
                    Modification::LoseKeywords(Keywords::FLYING),
                ],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &ELEMENTAL_BIRD, 1)),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).with_duration_first().joined(&[Join::And])])
    .card()
    .creating(&[&ELEMENTAL_BIRD, &EMBLEM]);
