// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Rex Nebula {1}{R}{W}
//! Legendary Creature — Human Pilot Employee, 2/2
//!
//! At the beginning of combat on your turn, choose target nonland permanent you control. Until end
//! of turn, it becomes a Vehicle artifact with base power and toughness each equal to its mana
//! value, and it gains crew 2 and "Crash Land — Whenever this Vehicle deals damage, roll a
//! six-sided die. If the result is equal to this Vehicle's mana value, sacrifice this Vehicle, then
//! it deals that much damage to any target."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// The sacrifice comes first, so a Vehicle that has left is what deals the damage, as it last
/// existed. The damage is the die's result, not what the sacrifice came to.
const SACRIFICE_AND_HIT: &[Effect] = &[
    sacrifice(this()),
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::DieResult,
    },
];

/// What Crash Land does after the roll.
const CRASH: Effect = if_then(
    Condition::Compare(
        Amount::DieResult,
        Comparison::Equal,
        Amount::ManaValue(Objects::This),
    ),
    &sequence(SACRIFICE_AND_HIT),
);

pub static CARD: CardDef = Printed::CaptainRexNebula
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[nonland(), yours()])))
            .effect(&modify(
                target(),
                &[
                    Modification::SetTypes(Types::ARTIFACT),
                    Modification::SetSubtype(Subtype::Vehicle),
                    Modification::SetBasePt(
                        &Amount::ManaValue(target()),
                        &Amount::ManaValue(target()),
                    ),
                    Modification::grant(0),
                    Modification::grant(1),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[
        Ability::crew(2),
        Ability::triggered(&Trigger::DEALS_DAMAGE)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[Effect::roll_d(6, &[]), CRASH])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REX: &str = Card::CaptainRexNebula;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const ALEXIOS: &str = Card::AlexiosDeimosOfKosmos;
    const TRAIL: &str = Card::CandyTrail;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Rex: a Food Clue becomes a Vehicle and nothing else")
            .interaction(&[TRAIL])
            .battlefield(P0, &[REX, TRAIL])
            .battlefield(P1, &[Card::Plains])
            .hand(P0, &[Card::Plains])
            .actions(&[
                // The land in hand gives a priority before combat, where an oracle starts too.
                ME.passes(),
                // Rex and the Clue, and no land.
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(TRAIL),
                Resolve,
                ME.has_subtype(TRAIL, Subtype::Vehicle, true),
                ME.has_subtype(TRAIL, Subtype::Food, false),
                ME.has_subtype(TRAIL, Subtype::Clue, false),
                ME.creature(TRAIL, false),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.has_subtype(TRAIL, Subtype::Food, true),
                ME.has_subtype(TRAIL, Subtype::Vehicle, false),
            ]),
        Scenario::new("Rex: noncombat damage crashes into the player chosen beforehand")
            .interaction(&[SORCERER])
            .rolls(&[3])
            .battlefield(P0, &[REX, SORCERER])
            .actions(&[
                ME.passes(),
                ME.targets(SORCERER),
                Resolve,
                ME.creature(SORCERER, false),
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                THEM.life(19),
                Resolve,
                ME.has(Zone::Graveyard, SORCERER, 1),
                THEM.life(16),
            ]),
        Scenario::new("Rex: a roll that misses the mana value keeps the Vehicle")
            .interaction(&[SORCERER])
            .rolls(&[2])
            .battlefield(P0, &[REX, SORCERER])
            .actions(&[
                ME.passes(),
                ME.targets(SORCERER),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.controls(SORCERER, 1),
                THEM.life(19),
            ]),
        Scenario::new("Rex: split combat damage crashes once, after Rex has died")
            .rolls(&[3])
            .battlefield(P0, &[REX, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .hand(P0, &[Card::Plains])
            .actions(&[
                // The land in hand gives a priority before combat, where an oracle starts too.
                ME.passes(),
                ME.targets(REX),
                Resolve,
                Action::activate_granted(P0, REX, 0),
                Resolve,
                ME.passes(),
                ME.attacks_with(REX),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                // Both blockers take lethal damage from Rex, and theirs kills him: one damage
                // event, one Crash Land.
                ME.targets_player(THEM),
                stack(1),
                ME.has(Zone::Graveyard, REX, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 2),
                Resolve,
                THEM.life(17),
                stack(0),
            ]),
        Scenario::new("Rex: no die is rolled once the Crash Land target has left")
            .interaction(&[SORCERER])
            .rolls(&[3])
            .battlefield(P0, &[REX, SORCERER, Prop::Vanilla])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.passes(),
                THEM.passes(),
                ME.targets(SORCERER),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.targets(Prop::Vanilla),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.controls(SORCERER, 1),
                stack(0),
            ]),
        Scenario::new("Rex: a Vehicle that can't be sacrificed still deals the damage")
            .interaction(&[ALEXIOS])
            .rolls(&[4])
            .battlefield(P0, &[REX, ALEXIOS, Prop::Vanilla])
            .hand(P0, &[Card::Plains])
            .actions(&[
                // The land in hand gives a priority before combat, where an oracle starts too.
                ME.passes(),
                ME.targets(ALEXIOS),
                Resolve,
                Action::activate_granted(P0, ALEXIOS, 0),
                ME.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                Resolve,
                ME.pt(ALEXIOS, 4, 4),
                ME.passes(),
                // Alexios attacks each combat if able.
                ME.attacks_with(ALEXIOS),
                ME.done_attacking(),
                ME.passes(),
                ME.passes(),
                ME.targets_player(THEM),
                THEM.life(16),
                Resolve,
                ME.controls(ALEXIOS, 1),
                THEM.life(12),
            ]),
    ];
}
