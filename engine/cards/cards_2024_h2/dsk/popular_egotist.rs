// Generated from the card store by `just card header`: notes go below the end marker.
//! Popular Egotist {2}{B}
//! Creature — Human Rogue, 3/2
//!
//! {1}{B}, Sacrifice another creature or enchantment: This creature gains indestructible until end
//! of turn. Tap it. (Damage and effects that say "destroy" don't destroy it.)
//! Whenever you sacrifice a permanent, target opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PopularEgotist
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]))],
        ))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
