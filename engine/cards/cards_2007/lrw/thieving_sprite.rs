// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieving Sprite {2}{B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! When this creature enters, target player reveals X cards from their hand, where X is the number
//! of Faeries you control. You choose one of those cards. That player discards that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_FAERIES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Faerie),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ThievingSprite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: target_player(),
                among: hand_of(&target_player()),
                count: Amount::Count(&YOUR_FAERIES),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(those()),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            discard_cards(those()),
        ]))])
    .card();
