// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastating Mastery {2}{W}{W}{W}{W}
//! Sorcery
//!
//! You may pay {2}{W}{W} rather than pay this spell's mana cost.
//! If the {2}{W}{W} cost was paid, an opponent chooses up to two nonland permanents they control
//! and returns them to their owner's hand.
//! Destroy all nonland permanents.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevastatingMastery
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::Paid(CastingKind::Alternative),
            &sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                Effect::ChooseCards {
                    player: Players::Chosen,
                    among: permanents_controlled_by(&Players::Chosen, nonland()),
                    count: Amount::Fixed(2),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose),
                },
                return_to_hand(those()),
            ]),
        ),
        destroy(permanents(nonland())),
    ]))])
    .casting(&[CastingOption::alternative(mana("{2}{W}{W}"), &[])])
    .card();
