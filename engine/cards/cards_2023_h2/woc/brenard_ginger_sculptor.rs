// Generated from the card store by `just card header`: notes go below the end marker.
//! Brenard, Ginger Sculptor {1}{G}{W}{U}
//! Legendary Creature — Human Artificer, 3/3
//!
//! Each creature you control that's a Food or a Golem gets +2/+2 and has trample.
//! Whenever another nontoken creature you control dies, you may exile it. If you do, create a token
//! that's a copy of that creature, except it's a 1/1 Food Golem artifact creature in addition to
//! its other types and it has "{2}, {T}, Sacrifice this token: You gain 3 life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BrenardGingerSculptor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Food),
                    Filter::Subtype(Subtype::Golem),
                ]),
                yours(),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may(you(), &exile(that_card_where_it_went())),
            if_then(
                Condition::Did,
                &create_copy_except(you(), that_card(), ExceptIx::new(0)),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddSubtype(Subtype::Food),
        CopyChange::AddSubtype(Subtype::Golem),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a dead creature comes back as a 3/3 Food Golem copy that feeds its owner")
            .interaction(&[Card::Murder])
            .hand(P0, &[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::BrenardGingerSculptor,
                    Card::GrizzlyBears,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, Card::GrizzlyBears, 1),
                ME.token_pt(Card::GrizzlyBears, 3, 3),
                ME.has_subtype(Card::GrizzlyBears, Subtype::Food, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates_granted(Card::GrizzlyBears, 0),
                Resolve,
                ME.life(23),
                ME.controls(Card::GrizzlyBears, 0),
            ]),
        Scenario::new("a copy of the Food Golem token is a Food Golem too")
            .interaction(&[Card::Murder, Card::Clone])
            .hand(P0, &[Card::Murder, Card::Clone])
            .battlefield(
                P0,
                &[
                    Card::BrenardGingerSculptor,
                    Card::GrizzlyBears,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                Resolve,
                ME.yes(),
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.controls(Card::GrizzlyBears, 2),
                ME.pt(Card::GrizzlyBears, 3, 3),
                ME.has_subtype(Card::GrizzlyBears, Subtype::Golem, true),
            ]),
        Scenario::new("declining leaves the card in the graveyard with no token")
            .interaction(&[Card::Murder])
            .hand(P0, &[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::BrenardGingerSculptor,
                    Card::GrizzlyBears,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.controls(Card::GrizzlyBears, 0),
            ]),
    ];
}
