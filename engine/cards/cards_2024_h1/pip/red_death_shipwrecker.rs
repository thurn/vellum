// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Death, Shipwrecker {U}{R}
//! Legendary Creature — Crab Mutant, 1/3
//!
//! Alluring Eyes — {T}: Goad target creature an opponent controls. That player draws a card. You
//! add {R}. (Until your next turn, that creature attacks each combat if able and attacks a player
//! other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedDeathShipwrecker
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            goad(target()),
            Effect::Draw {
                player: controller_of(target()),
                count: Amount::Fixed(1),
            },
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Alluring Eyes")])
    .wordings(&[Wording::of(0).says_you_at(&[2])])
    .card();
