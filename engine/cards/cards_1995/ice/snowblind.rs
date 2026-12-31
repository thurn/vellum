// Generated from the card store by `just card header`: notes go below the end marker.
//! Snowblind {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -X/-Y. If that creature is attacking, X is the number of snow lands
//! defending player controls. Otherwise, X is the number of snow lands its controller controls. Y
//! is equal to X or to enchanted creature's toughness minus 1, whichever is smaller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_LANDS: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::SNOW),
]);

const X: &Amount = &Amount::If {
    condition: &Condition::Is(Objects::AttachedTo, Filter::Attacking),
    then: &Amount::Count(&permanents_controlled_by(
        &Players::DefendingPlayer,
        SNOW_LANDS,
    )),
    otherwise: &Amount::Count(&permanents_controlled_by(
        &controller_of(Objects::AttachedTo),
        SNOW_LANDS,
    )),
};

// The lesser of X and the toughness minus 1: X less what X is over that.
const Y: &Amount = &Amount::Difference(
    X,
    &Amount::Difference(
        X,
        &Amount::Difference(&Amount::Toughness(Objects::Those), &Amount::Fixed(1)),
    ),
);

pub static CARD: CardDef = Printed::Snowblind
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(X, Y, PtSigns::Minus)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNOWBLIND: &str = Card::Snowblind;
    const SNOW: &str = Card::SnowCoveredForest;
    const GROWTH: &str = Card::GiantGrowth;
    const FORESTS: &[&str] = &[Card::Forest, Card::Forest, Card::Forest, Card::Forest];

    const EIGHT: &[&str] = &[Card::Forest; 8];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("X is the number of snow lands its controller controls")
            .battlefield(P0, &[SNOW, SNOW, SNOW, SNOW])
            .battlefield(P1, &[Prop::GreenWhiteCreature, SNOW, Card::Forest])
            .hand(P0, &[SNOWBLIND])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                THEM.pt(Prop::GreenWhiteCreature, 2, 2),
            ]),
        Scenario::new("Snowblind leaves a creature one toughness")
            .battlefield(P0, FORESTS)
            .battlefield(P1, &[Prop::GreenWhiteCreature, SNOW, SNOW, SNOW, SNOW])
            .hand(P0, &[SNOWBLIND])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                THEM.pt(Prop::GreenWhiteCreature, -1, 1),
            ]),
        Scenario::new("while it attacks X is the number defending player controls")
            .battlefield(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    SNOW,
                    SNOW,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[SNOW])
            .hand(P0, &[SNOWBLIND])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                ME.pt(Prop::GreenWhiteCreature, 1, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.pt(Prop::GreenWhiteCreature, 2, 2),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                advance_to(1, TurnStep::PostcombatMain),
                ME.pt(Prop::GreenWhiteCreature, 1, 1),
            ]),
        Scenario::new("defending player is the one of two opponents it attacks")
            .seats(3)
            .battlefield(P0, FORESTS)
            .permanents(P0, &[Permanent::new(Prop::GreenWhiteCreature)])
            .battlefield(P1, &[SNOW, SNOW])
            .battlefield(P2, &[SNOW])
            .hand(P0, &[SNOWBLIND])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                ME.pt(Prop::GreenWhiteCreature, 3, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.pt(Prop::GreenWhiteCreature, 2, 2),
            ]),
        Scenario::new("a +1/+1 counter counts toward the toughness that Y reads")
            .battlefield(P0, FORESTS)
            .battlefield(P1, &[SNOW, SNOW, SNOW, SNOW])
            .permanents(
                P1,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1)],
            )
            .hand(P0, &[SNOWBLIND])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                THEM.pt(Prop::GreenCreature, -1, 1),
            ]),
        // What Snowblind does depends on the other effects of its layer (see CR 613.8a), so a later
        // one still applies before it: 5/5, then -4/-4.
        Scenario::new("a later Giant Growth applies before Snowblind")
            .interaction(&[GROWTH])
            .battlefield(P0, EIGHT)
            .battlefield(P1, &[Prop::GreenCreature, SNOW, SNOW, SNOW, SNOW])
            .hand(P0, &[SNOWBLIND, GROWTH])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                THEM.pt(Prop::GreenCreature, -2, 1),
                ME.casts(GROWTH),
                Resolve,
                THEM.pt(Prop::GreenCreature, 1, 1),
            ]),
        Scenario::new("a second Snowblind reads the toughness that the first left")
            .battlefield(P0, EIGHT)
            .battlefield(P1, &[Prop::GreenWhiteCreature, SNOW, SNOW])
            .hand(P0, &[SNOWBLIND, SNOWBLIND])
            .actions(&[
                ME.casts(SNOWBLIND),
                Resolve,
                THEM.pt(Prop::GreenWhiteCreature, 1, 1),
                ME.casts(SNOWBLIND),
                Resolve,
                THEM.pt(Prop::GreenWhiteCreature, -1, 1),
            ]),
    ];
}
