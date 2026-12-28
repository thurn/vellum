// Generated from the card store by `just card header`: notes go below the end marker.
//! Blastoneuron {3}{B}
//! Creature — Jellyfish Leech, 2/2
//!
//! Flying
//! When this creature enters, exile target creature card with mana value 3 or less from your
//! graveyard. Create a token that's a copy of it. That token gains haste. Sacrifice it at the
//! beginning of the next end step.
//! Whenever one or more cards leave your graveyard, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blastoneuron
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_copy(you(), those()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Token)),
            (3, Reference::It),
        ]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEURON: &str = Card::Blastoneuron;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the token copy drains and is sacrificed at the end step")
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
                .graveyard(P0, &[ELK])
                .hand(P0, &[NEURON])
                .actions(&[
                    ME.casts(NEURON),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.controls(ELK, 1),
                    ME.life(21),
                    THEM.life(19),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    ME.controls(ELK, 0),
                ]),
        ];
}
