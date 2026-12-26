// Generated from the card store by `just card header`: notes go below the end marker.
//! Split the Party {3}{U}{U}
//! Sorcery
//!
//! Choose target player. Return half the creatures they control to their owner's hand, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEIRS: Objects = permanents_controlled_by(&target_player(), creature());

pub static CARD: CardDef = Printed::SplitTheParty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: permanents_controlled_by(&target_player(), creature()),
                count: Amount::Half {
                    of: &Amount::Count(&THEIRS),
                    round_up: true,
                },
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            return_to_hand(those()),
        ]))])
    .card();
