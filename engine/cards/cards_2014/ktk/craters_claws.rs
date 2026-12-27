// Generated from the card store by `just card header`: notes go below the end marker.
//! Crater's Claws {X}{R}
//! Sorcery
//!
//! Crater's Claws deals X damage to any target.
//! Ferocious — Crater's Claws deals X plus 2 damage instead if you control a creature with power 4
//! or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CratersClaws
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Plus(2, &Amount::X),
            },
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Ferocious")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLAWS: &str = Card::CratersClaws;
    const BALOTH: &str = Card::RumblingBaloth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Crater's Claws kills a 2/2 with X of 0")
            .interaction(&[BALOTH])
            .hand(P0, &[CLAWS])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, BALOTH])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(CLAWS),
                ME.x(0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        Scenario::new("Crater's Claws deals three with X of 1 when a second 4/4 stays")
            .interaction(&[BALOTH, Card::SerraAngel, Card::Unsummon])
            .hand(P0, &[CLAWS])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, BALOTH, Card::SerraAngel],
            )
            .hand(P1, &[Card::Unsummon])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(CLAWS),
                ME.x(1),
                ME.targets_player(THEM),
                THEM.casts(Card::Unsummon),
                THEM.targets(BALOTH),
                Resolve,
                ME.controls(Card::SerraAngel, 1),
                THEM.life(17),
            ]),
        Scenario::new("Crater's Claws deals only X when the last 4/4 leaves")
            .interaction(&[BALOTH, Card::Unsummon])
            .hand(P0, &[CLAWS])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    BALOTH,
                    Prop::GreenWhiteCreature,
                ],
            )
            .hand(P1, &[Card::Unsummon])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(CLAWS),
                ME.x(1),
                ME.targets_player(THEM),
                THEM.casts(Card::Unsummon),
                THEM.targets(BALOTH),
                Resolve,
                ME.has(Zone::Hand, BALOTH, 1),
                THEM.life(19),
            ]),
    ];
}
