// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya, Intangible Slayer {3}{W}{W}{B}{B}
//! Legendary Planeswalker — Kaya, loyalty 6
//!
//! Hexproof
//! +2: Each opponent loses 3 life and you gain 3 life.
//! 0: You draw two cards. Then each opponent may scry 1.
//! −3: Exile target creature or enchantment. If it wasn't an Aura, create a token that's a copy of
//! it, except it's a 1/1 white Spirit creature with flying in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = Printed::KayaIntangibleSlayer
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            lose_life(each_opponent(), 3),
            gain_life(you(), 3),
        ])),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            draw(you(), 2),
            may(each_opponent(), &scry(each_opponent(), 1)),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ])))
            .effect(&if_else(
                Condition::Is(target(), Filter::Not(&Filter::Subtype(Subtype::Aura))),
                &sequence(&[
                    exile(target()),
                    create_copy_except(you(), those(), ExceptIx::new(0)),
                ]),
                &exile(target()),
            )),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::Colors(ColorWords::new(Colors::WHITE)),
        CopyChange::AddSubtype(Subtype::Spirit),
        CopyChange::AddCardTypes(Types::CREATURE),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
