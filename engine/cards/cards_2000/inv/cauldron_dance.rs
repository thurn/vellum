// Generated from the card store by `just card header`: notes go below the end marker.
//! Cauldron Dance {4}{B}{R}
//! Instant
//!
//! Cast this spell only during combat.
//! Return target creature card from your graveyard to the battlefield. That creature gains haste.
//! Return it to your hand at the beginning of the next end step.
//! You may put a creature card from your hand onto the battlefield. That creature gains haste. Its
//! controller sacrifices it at the beginning of the next end step.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CauldronDance
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
                sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
