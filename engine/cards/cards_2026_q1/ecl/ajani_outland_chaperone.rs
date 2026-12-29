// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Outland Chaperone {1}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 3
//!
//! +1: Create a 1/1 green and white Kithkin creature token.
//! −2: Ajani deals 4 damage to target tapped creature.
//! −8: Look at the top X cards of your library, where X is your life total. You may put any number
//! of nonland permanent cards with mana value 3 or less from among them onto the battlefield. Then
//! shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ajani, Outland Chaperone
static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::AjaniOutlandChaperone
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &KITHKIN, 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::activated(Cost::loyalty(-8))
            .where_x()
            .effect(&dig_looking(
                you(),
                Amount::Life(Players::You),
                Taken::Choose(&Choose {
                    count: u8::MAX,
                    up_to: true,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Types(Types::LAND)),
                        mana_value_at_most(3),
                    ]),
                    to: PutTo::Battlefield { tapped: false },
                    different: None,
                }),
                LibraryRest::Shuffled,
            )),
    ])
    .card()
    .creating(&[&KITHKIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ajani -8 with an empty eligible set still shuffles")
            .permanents(
                P0,
                &[Permanent::new(Card::AjaniOutlandChaperone).counters(CounterKind::Loyalty, 8)],
            )
            .life(P0, 2)
            .library(
                P0,
                &[Card::Plains, Card::Mountain, Card::Forest, Card::Island],
            )
            .actions(&[
                ME.activates(Card::AjaniOutlandChaperone, 2),
                Resolve,
                ME.controls(Card::Plains, 0),
                ME.controls(Card::Mountain, 0),
                ME.has_cards(Zone::Library, 4),
            ]),
        Scenario::new(
            "Ajani -8 puts eligible nonland permanents MV 3 or less onto the battlefield",
        )
        .interaction(&[Card::SolRing])
        .permanents(
            P0,
            &[Permanent::new(Card::AjaniOutlandChaperone).counters(CounterKind::Loyalty, 8)],
        )
        .life(P0, 3)
        .library(
            P0,
            &[
                Card::GrizzlyBears,
                Card::Plains,
                Card::SolRing,
                Card::Island,
            ],
        )
        .actions(&[
            ME.activates(Card::AjaniOutlandChaperone, 2),
            Resolve,
            ME.picks_up_to(Card::GrizzlyBears),
            ME.picks_up_to(Card::SolRing),
            ME.controls(Card::GrizzlyBears, 1),
            ME.controls(Card::SolRing, 1),
            ME.controls(Card::Plains, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    ];
}
