// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Coliseum
//! Land
//!
//! {T}: Add {U}. This land deals 1 damage to you.
//! Threshold — {U}, {T}, Sacrifice this land: Target player draws three cards, then discards three
//! cards. Activate only if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidColiseum
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Blue)),
                deal_damage_to(you(), 1),
            ]),
        ),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 3),
                discard(target_player(), 3),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
