// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatterskull Smashing {X}{R}{R}
//! Sorcery
//!
//! Shatterskull Smashing deals X damage divided as you choose among up to two target creatures
//! and/or planeswalkers. If X is 6 or more, Shatterskull Smashing deals twice X damage divided as
//! you choose among them instead.
//!
//! Shatterskull, the Hammer Pass
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

/// X damage, or twice X damage if X is 6 or more.
static TOTAL: Amount = Amount::If {
    condition: &Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(6)),
    then: &Amount::Times(2, &Amount::X),
    otherwise: &Amount::X,
};

pub static CARD: CardDef = card_with_shape(
    Card::ShatterskullSmashing,
    PrintedShape::ShatterskullSmashing,
    &[
        Printed::ShatterskullSmashing.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&TOTAL),
                },
            })]),
        Printed::ShatterskullTheHammerPass.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::ShatterskullSmashing;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const AIR: &str = Card::AirElemental;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, &[Card::Mountain; 8])
        .battlefield(P1, &[BEARS, GIANT, AIR]);

    const fn share(n: u64) -> Action {
        ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("with X five it divides five damage")
            .actions(&[
                ME.casts(SPELL),
                ME.x(5),
                ME.target_count(2),
                ME.targets(GIANT),
                ME.targets(AIR),
                share(3),
                Resolve,
                THEM.has(Zone::Graveyard, GIANT, 1),
                THEM.controls(AIR, 1),
            ]),
        BASE.titled("with X six it divides twelve damage")
            .actions(&[
                ME.casts(SPELL),
                ME.x(6),
                ME.target_count(2),
                ME.targets(GIANT),
                ME.targets(AIR),
                share(8),
                Resolve,
                THEM.has(Zone::Graveyard, GIANT, 1),
                THEM.has(Zone::Graveyard, AIR, 1),
            ]),
        BASE.titled("a target gets at least one damage")
            .actions(&[
                ME.casts(SPELL),
                ME.x(5),
                ME.target_count(2),
                ME.targets(BEARS),
                ME.targets(AIR),
                share(1),
                Resolve,
                THEM.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, AIR, 1),
            ]),
        BASE.titled("it may have no target").actions(&[
            ME.casts(SPELL),
            ME.x(6),
            ME.target_count(0),
            Resolve,
            ME.has(Zone::Graveyard, SPELL, 1),
            THEM.controls(BEARS, 1),
        ]),
        BASE.titled("an illegal target's share is not dealt elsewhere")
            .interaction(&[Card::Shock])
            .hand(P1, &[Card::Shock])
            .battlefield(P1, &[BEARS, GIANT, Card::Mountain])
            .actions(&[
                ME.casts(SPELL),
                ME.x(5),
                ME.target_count(2),
                ME.targets(GIANT),
                share(1),
                THEM.casts(Card::Shock),
                THEM.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(GIANT, 1),
            ]),
    ];
}
