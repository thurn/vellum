// Generated from the card store by `just card header`: notes go below the end marker.
//! Archery Training {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, you may put an arrow counter on this Aura.
//! Enchanted creature has "{T}: This creature deals X damage to target attacking or blocking
//! creature, where X is the number of arrow counters on Archery Training."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcheryTraining
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Arrow, 1))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .where_x(),
    ])
    .wordings(&[Wording::of(2).refers(&[(2, Reference::Name)])])
    .grants(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Counters(Objects::Granter, CounterKind::Arrow),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAINING: &str = Card::ArcheryTraining;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Archery Training gives an attacker damage for each arrow counter")
            .hand(P0, &[TRAINING])
            .battlefield(P0, &[Card::Plains, Prop::Vanilla])
            .actions(&[
                ME.casts(TRAINING),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.counters(TRAINING, CounterKind::Arrow, 1),
                ME.attacks_with(Prop::Vanilla),
                ME.activates_granted(Prop::Vanilla, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        // The Aura's counters are read as it last was (see CR 608.2h).
        Scenario::new("Archery Training counts its arrows after it has left")
            .hand(P0, &[TRAINING, Card::Disenchant])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla])
            .actions(&[
                ME.casts(TRAINING),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.attacks_with(Prop::Vanilla),
                ME.activates_granted(Prop::Vanilla, 0),
                ME.targets(Prop::Vanilla),
                ME.casts(Card::Disenchant),
                ME.targets(TRAINING),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
