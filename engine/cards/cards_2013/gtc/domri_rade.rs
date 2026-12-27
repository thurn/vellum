// Generated from the card store by `just card header`: notes go below the end marker.
//! Domri Rade {1}{R}{G}
//! Legendary Planeswalker — Domri, loyalty 3
//!
//! +1: Look at the top card of your library. If it's a creature card, you may reveal it and put it
//! into your hand.
//! −2: Target creature you control fights another target creature.
//! −7: You get an emblem with "Creatures you control have double strike, trample, hexproof, and
//! haste."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static EMBLEM: CardDef = card(
    "Domri Rade Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::AddKeywords(Keywords::HEXPROOF),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])],
);

pub static CARD: CardDef = Printed::DomriRade
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&dig_choose(
            you(),
            1,
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Top,
        )),
        Ability::activated(Cost::loyalty(-2))
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::creature().distinct(),
            ])
            .effect(&fight(target(), nth_target(1))),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
