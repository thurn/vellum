// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Patrol {3}{G}
//! Creature — Human Soldier, 3/2
//!
//! {1}{G}, {T}: Create a 0/1 green Wall creature token with defender named Wood.
//! Sacrifice a token named Wood: Add {R}.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOOD: CardDef = unprinted_token(
    "Wood",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Wall]),
    Colors::GREEN,
    Some((0, 1)),
)
.keywords(Keywords::DEFENDER)
.card();

pub static CARD: CardDef = Printed::JunglePatrol
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &WOOD,
            1,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
                Filter::Token,
                Filter::Named("Wood"),
            ]))]),
            ManaSet::one(ManaColor::Red),
        ),
    ])
    .card()
    .creating(&[&WOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Jungle Patrol sacrifices its Wood token for red mana")
                .battlefield(P0, &[Card::JunglePatrol, Card::Forest, Card::Forest])
                .actions(&[
                    ME.activates(Card::JunglePatrol, 0),
                    Resolve,
                    ME.controls("Wood", 1),
                    ME.activates(Card::JunglePatrol, 1),
                    ME.controls("Wood", 0),
                    ME.mana(ManaColor::Red, 1),
                ]),
        ];
}
