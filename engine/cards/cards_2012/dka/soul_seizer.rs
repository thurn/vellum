// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Seizer {3}{U}{U}
//! Creature — Spirit, 1/3
//!
//! Flying
//! When this creature deals combat damage to a player, you may transform it. If you do, attach it
//! to target creature that player controls.
//!
//! Ghastly Haunting
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SoulSeizer,
    PrintedShape::SoulSeizer,
    &[
        Printed::SoulSeizer
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::deals_damage(
                vellum_card::Subject::This,
                vellum_card::Dealing::Combat,
                vellum_card::DealtTo::Player,
            ))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::ThatPlayer),
            ])))
            .effect(&sequence(&[
                may(you(), &transform(this())),
                if_then(Condition::Did, &attach(this(), target())),
            ]))]),
        Printed::GhastlyHaunting.abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::Control],
            }),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature taken by Ghastly Haunting returns to its owner when Clear destroys the Haunting")
                .interaction(&[Card::Clear])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::SoulSeizer])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::CrawWurm, Card::Plains, Card::Plains])
                .hand(P1, &[Card::Clear])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P0, DecisionKind::Attacker, Card::SoulSeizer),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::assert(Assertion::Controls { player: P0, card: Card::CrawWurm, count: 1 }),
Action::cast(P1, Card::Clear),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 19,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::GhastlyHaunting,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::SoulSeizer,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::CrawWurm,
                        count: 1,
                    }),
                ]),
        ];
}
