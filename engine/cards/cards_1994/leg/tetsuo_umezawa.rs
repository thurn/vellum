// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetsuo Umezawa {U}{B}{R}
//! Legendary Creature — Human Archer, 3/3
//!
//! Tetsuo Umezawa can't be the target of Aura spells.
//! {U}{B}{B}{R}, {T}: Destroy target tapped or blocking creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetsuoUmezawa
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedBySpells {
                objects: Objects::This,
                spells: Filter::Subtype(Subtype::Aura),
            },
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{U}{B}{B}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Tapped, Filter::Blocking]),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an Aura spell can target any creature but Tetsuo Umezawa")
            .interaction(&[Card::HolyStrength])
            .battlefield(P0, &[Card::TetsuoUmezawa, Prop::Vanilla, Card::Plains])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::HolyStrength])
            .actions(&[
                ME.casts(Card::HolyStrength),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 3),
            ]),
        Scenario::new("Tetsuo Umezawa destroys a blocking creature")
            .battlefield(
                P0,
                &[
                    Card::TetsuoUmezawa,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.activates(Card::TetsuoUmezawa, 1),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
