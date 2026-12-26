// Generated from the card store by `just card header`: notes go below the end marker.
//! Feather, the Redeemed {R}{W}{W}
//! Legendary Creature — Angel, 3/4
//!
//! Flying
//! Whenever you cast an instant or sorcery spell that targets a creature you control, exile that
//! card instead of putting it into your graveyard as it resolves. If you do, return it to your hand
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AT_YOUR_CREATURE: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: creature_you_control(),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::FeatherTheRedeemed
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&AT_YOUR_CREATURE).effect(&Effect::OnStack(
            StackEffect::ExileAndReturnAtEndStep(Objects::TriggeredOnIn(Zone::Stack)),
        )),
    ])
    .card();
