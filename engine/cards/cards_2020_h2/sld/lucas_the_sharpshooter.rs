// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucas, the Sharpshooter {U}{R}
//! Legendary Creature — Human, 1/3
//!
//! {T}, Sacrifice an artifact: Lucas, the Sharpshooter deals 1 damage to target creature. Goad that
//! creature. (Until your next turn, that creature attacks each combat if able and attacks a player
//! other than you if able.)
//! Friends forever (You can have two commanders if both have friends forever.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LucasTheSharpshooter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            goad(target()),
        ])),
        Ability::commander_keyword(CommanderKeyword::FriendsForever),
    ])
    .card();
