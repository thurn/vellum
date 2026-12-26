// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazotep Quarry
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}, Sacrifice a creature: Add one mana of any color.
//! {X}{2}, {T}, Sacrifice a Desert: Exile target creature card with mana value X from your
//! graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie. Activate only as
//! a sorcery.
// End of the generated card header.
// Provisional (unread 3dcfc28027f4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LazotepQuarry
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(
            mana("{X}{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_is_x(),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_copy_except(you(), those(), ExceptIx::new(0)),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 4),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Zombie),
    ])])
    .card();
