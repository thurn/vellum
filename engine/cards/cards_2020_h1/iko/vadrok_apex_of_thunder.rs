// Generated from the card store by `just card header`: notes go below the end marker.
//! Vadrok, Apex of Thunder {U}{R}{W}
//! Legendary Creature — Elemental Dinosaur Cat, 3/3
//!
//! Mutate {1}{W/U}{R}{R} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Flying, first strike
//! Whenever this creature mutates, you may cast target noncreature card with mana value 3 or less
//! from your graveyard without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VadrokApexOfThunder
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&may_cast_on(
                you(),
                target(),
                &const {
                    CastTerms::FREE.spells(
                        const {
                            &Filter::All(&[
                                Filter::Not(&Filter::Types(Types::CREATURE)),
                                mana_value_at_most(3),
                            ])
                        },
                    )
                },
            )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::mutate(mana("{1}{W/U}{R}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VADROK: &str = Card::VadrokApexOfThunder;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vadrok casts a noncreature card from your graveyard when it mutates")
                .interaction(&[BOLT])
                .hand(P0, &[VADROK])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Plains,
                        Prop::Vanilla,
                    ],
                )
                .graveyard(P0, &[BOLT])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: VADROK,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    Resolve,
                    ME.yes(),
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
