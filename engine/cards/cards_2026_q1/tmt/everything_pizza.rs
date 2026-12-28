// Generated from the card store by `just card header`: notes go below the end marker.
//! Everything Pizza {2}
//! Artifact — Food
//!
//! When this artifact enters, search your library for a basic land card, reveal it, put it into
//! your hand, then shuffle.
//! {2}{W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Target player gains 3 life and draws a card.
//! Each of your opponents discards a card. This artifact deals 3 damage to any target. Put three
//! +1/+1 counters on up to one target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::EverythingPizza
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(
            mana("{2}{W}{U}{B}{R}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::any_target(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()),
        ])
        .effect(&sequence(&[
            gain_life(target_player(), 3),
            draw(target_player(), 1),
            discard(each_opponent(), 1),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(3),
            },
            add_counters(nth_target(2), CounterKind::PlusOne, 3),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PIZZA: &str = Card::EverythingPizza;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Everything Pizza makes both opponents discard and splits its targets")
                .seats(3)
                .battlefield(
                    P0,
                    &[
                        PIZZA,
                        Prop::Vanilla,
                        Card::Plains,
                        Card::Island,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P1, &[Card::Island])
                .library(P2, &[Card::Island])
                .actions(&[
                    ME.activates(PIZZA, 1),
                    ME.targets_player(Player(P2)),
                    ME.targets_player(Player(P1)),
                    ME.target_count(1),
                    Resolve,
                    Player(P1).life(17),
                    Player(P2).life(23),
                    Player(P1).has(Zone::Graveyard, Card::Island, 1),
                    Player(P2).has(Zone::Graveyard, Card::Island, 1),
                    ME.pt(Prop::Vanilla, 5, 4),
                ]),
        ];
}
