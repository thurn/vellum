// Generated from the card store by `just card header`: notes go below the end marker.
//! Campsite Cuisine {1}{G}
//! Enchantment
//!
//! Whenever this enchantment or a legendary creature you control enters, create a Food token.
//! Whenever you attack, you may sacrifice X Foods. When you do, up to X target attacking creatures
//! each get +3/+3 and gain trample and indestructible until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static YOUR_FOODS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Food),
    Filter::Whose(&Players::You),
]));

const ARRIVES: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CampsiteCuisine
    .abilities(&[
        Ability::triggered(&ARRIVES).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            choose_any_number(you(), YOUR_FOODS, Prompt::new(Purpose::Sacrifice)),
            sacrifice(those()),
            reflexive_carrying(if_you_do(), 2, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use crate::tokens::FOOD_TOKEN;

    const CUISINE: &str = Card::CampsiteCuisine;

    const ATTACKERS_AND_FOODS: &[Permanent] = &[
        Permanent::new(CUISINE),
        Permanent::new(Prop::Vanilla),
        Permanent::new(Prop::GreenCreature),
        Permanent::token(FOOD_TOKEN),
        Permanent::token(FOOD_TOKEN),
    ];

    const fn attacks(title: &'static str) -> Scenario {
        Scenario::new(title)
            .permanents(P0, ATTACKERS_AND_FOODS)
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Forest; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        attacks("one Food sacrificed allows one target").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.attacks_with(Prop::GreenCreature),
            Resolve,
            ME.picks_up_to(FOOD_TOKEN),
            ME.done_picking(),
            ME.controls(FOOD_TOKEN, 1),
            ME.target_count(1),
            ME.targets(Prop::Vanilla),
            stack(1),
            Resolve,
            ME.pt(Prop::Vanilla, 5, 4),
            ME.pt(Prop::GreenCreature, 2, 2),
        ]),
        attacks("sacrificing no Food triggers nothing").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.done_attacking(),
            Resolve,
            ME.done_picking(),
            ME.controls(FOOD_TOKEN, 2),
            stack(0),
        ]),
    ];
}
