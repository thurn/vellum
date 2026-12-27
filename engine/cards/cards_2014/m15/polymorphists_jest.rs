// Generated from the card store by `just card header`: notes go below the end marker.
//! Polymorphist's Jest {1}{U}{U}
//! Instant
//!
//! Until end of turn, each creature target player controls loses all abilities and becomes a blue
//! Frog with base power and toughness 1/1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolymorphistsJest
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&modify(
            permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLUE),
                Modification::SetSubtype(Subtype::Frog),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An artifact creature made a Frog is still an artifact")
                .interaction(&[Card::Shatter])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::PolymorphistsJest, Card::Shatter])
                .battlefield(P1, &[Card::Ornithopter])
                .actions(&[
                    ME.casts(Card::PolymorphistsJest),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.casts(Card::Shatter),
                    Resolve,
                    THEM.has(Zone::Graveyard, Card::Ornithopter, 1),
                ]),
        ];
}
