// Generated from the card store by `just card header`: notes go below the end marker.
//! Duplicant {6}
//! Artifact Creature — Shapeshifter, 2/4
//!
//! Imprint — When this creature enters, you may exile target nontoken creature.
//! As long as a card exiled with this creature is a creature card, this creature has the power,
//! toughness, and creature types of the last creature card exiled with it. It's still a
//! Shapeshifter.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card exiled with this creature is a creature card."
const EXILED: Amount = Amount::Count(&matching(&exiled_with_this(), creature()));

pub static CARD: CardDef = Printed::Duplicant
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            ))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                EXILED,
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[
                Modification::CopyCreatureTypesFrom(&Objects::LastExiledCreatureWithThis),
                Modification::AddSubtype(Subtype::Shapeshifter),
                Modification::SetBasePt(
                    &Amount::Power(Objects::LastExiledCreatureWithThis),
                    &Amount::Toughness(Objects::LastExiledCreatureWithThis),
                ),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DUPLICANT: &str = Card::Duplicant;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "it takes the exiled creature card's numbers and types and stays a Shapeshifter",
        )
        .battlefield(P0, &[Card::Swamp; 6])
        .hand(P0, &[DUPLICANT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(DUPLICANT),
            Resolve,
            ME.pt(DUPLICANT, 2, 4),
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.pt(DUPLICANT, 2, 2),
            ME.has_subtype(DUPLICANT, Subtype::Bear, true),
            ME.has_subtype(DUPLICANT, Subtype::Shapeshifter, true),
        ]),
        Scenario::new("a second Duplicant takes its types while the first one reads its own")
            .battlefield(P0, &[Card::Swamp; 12])
            .hand(P0, &[DUPLICANT, DUPLICANT])
            .battlefield(P1, &[BEARS, Prop::Flier])
            .actions(&[
                ME.casts(DUPLICANT),
                Resolve,
                ME.targets(BEARS),
                Resolve,
                ME.yes(),
                ME.casts(DUPLICANT),
                Resolve,
                ME.targets(Prop::Flier),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Exile, Prop::Flier, 1),
            ]),
    ];
}
