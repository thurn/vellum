// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana of the Dark Realms {2}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 3
//!
//! +1: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.
//! −3: Target creature gets +X/+X or -X/-X until end of turn, where X is the number of Swamps you
//! control.
//! −6: You get an emblem with "Swamps you control have '{T}: Add {B}{B}{B}{B}.'"
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Swamps you control".
static SWAMPS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Swamp),
    yours(),
])));

pub static EMBLEM: CardDef = card(
    "Liliana of the Dark Realms Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Swamp),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Black, 4))])],
);

pub static CARD: CardDef = Printed::LilianaOfTheDarkRealms
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&search(
            you(),
            Filter::Subtype(Subtype::Swamp),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&one_of(&[
                modify(
                    target(),
                    &[Modification::pt_by(&SWAMPS, &SWAMPS, PtSigns::Plus)],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::pt_by(&SWAMPS, &SWAMPS, PtSigns::Minus)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
