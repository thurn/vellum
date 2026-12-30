// Generated from the card store by `just card header`: notes go below the end marker.
//! Brenard, Ginger Sculptor {1}{G}{W}{U}
//! Legendary Creature — Human Artificer, 3/3
//!
//! Each creature you control that's a Food or a Golem gets +2/+2 and has trample.
//! Whenever another nontoken creature you control dies, you may exile it. If you do, create a token
//! that's a copy of that creature, except it's a 1/1 Food Golem artifact creature in addition to
//! its other types and it has "{2}, {T}, Sacrifice this token: You gain 3 life."
// End of the generated card header.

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

    pub const SCENARIOS: &[Scenario] = &[];
}
