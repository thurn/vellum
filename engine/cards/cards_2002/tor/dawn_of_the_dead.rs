// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn of the Dead {2}{B}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you lose 1 life.
//! At the beginning of your upkeep, you may return target creature card from your graveyard to the
//! battlefield. That creature gains haste until end of turn. Exile it at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnOfTheDead
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                may(you(), &return_to_battlefield(target())),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).says_you(),
        Wording::of(1).refers(&[
            (0, Reference::That(ReferenceNoun::Creature)),
            (1, Reference::It),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAWN: &str = Card::DawnOfTheDead;

    pub const SCENARIOS: &[Scenario] = &[
        // The returned creature is exiled at the end step of the same turn.
        Scenario::new("returns a creature at upkeep and exiles it at the end step")
            .battlefield(P0, &[DAWN])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: DAWN,
                        ability: 0,
                    },
                ),
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.life(19),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
