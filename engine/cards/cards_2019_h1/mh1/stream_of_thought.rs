// Generated from the card store by `just card header`: notes go below the end marker.
//! Stream of Thought {U}
//! Sorcery
//!
//! Target player mills four cards. You shuffle up to four cards from your graveyard into your
//! library.
//! Replicate {2}{U}{U} (When you cast this spell, copy it for each time you paid its replicate
//! cost. You may choose new targets for the copies.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreamOfThought
    .casting(&[CastingOption::Replicate {
        cost: mana("{2}{U}{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                mill(target_player(), 4),
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                    count: Amount::Fixed(4),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose),
                },
                shuffle_into(you(), those()),
            ])),
    ])
    .card();
