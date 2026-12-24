// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of Gathering {4}{G}{G}
//! Sorcery
//!
//! Choose up to five {P} worth of modes. You may choose the same mode more than once.
//! {P} — Put a +1/+1 counter on a creature you control. It gains vigilance and trample until end of
//! turn.
//! {P}{P} — Choose artifact or enchantment. Destroy all permanents of the chosen type.
//! {P}{P}{P} — Draw cards equal to the greatest power among creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_ENCHANTMENT: Filter = Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT));

static MODAL: Modal = Modal::choose(
    ModeCount::pawprints(5),
    &[
        Mode::new(
            &sequence(&[
                choose(
                    you(),
                    permanents(creature_you_control()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::PlusOne, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(
                        Keywords::VIGILANCE.union(Keywords::TRAMPLE),
                    )],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        )
        .pawprints(1),
        Mode::new(
            &sequence(&[
                choose_type_among(you(), &ARTIFACT_OR_ENCHANTMENT),
                destroy(permanents(Filter::Chosen(ChosenKind::CardType))),
            ]),
            &[],
        )
        .pawprints(2),
        Mode::new(
            &Effect::Draw {
                player: you(),
                count: Amount::Greatest(Stat::Power, &permanents(creature_you_control())),
            },
            &[],
        )
        .pawprints(3),
    ],
)
.repeating();

pub static CARD: CardDef = Printed::SeasonOfGathering
    .abilities(&[Ability::modal(&MODAL)])
    .card();
