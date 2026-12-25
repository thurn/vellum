// Generated from the card store by `just card header`: notes go below the end marker.
//! Mount Doom
//! Legendary Land
//!
//! {T}, Pay 1 life: Add {B} or {R}.
//! {1}{B}{R}, {T}: Mount Doom deals 1 damage to each opponent.
//! {5}{B}{R}, {T}, Sacrifice Mount Doom and a legendary artifact: Choose up to two creatures, then
//! destroy the rest. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_ARTIFACT: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Types(Types::ARTIFACT),
]);

pub static CARD: CardDef = Printed::MountDoom
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet {
                colors: 0b00_1100,
                amount: 1,
            },
        ),
        Ability::activated(Cost::of(mana("{1}{B}{R}"), &[CostPart::TAP])).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
        Ability::activated(Cost::of(
            mana("{5}{B}{R}"),
            &[
                CostPart::TAP,
                CostPart::SACRIFICE,
                CostPart::sacrifice(LEGENDARY_ARTIFACT),
            ],
        ))
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: permanents(creature()),
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            destroy(except_those(&permanents(creature()))),
        ]))
        .as_a_sorcery(),
    ])
    .card();
