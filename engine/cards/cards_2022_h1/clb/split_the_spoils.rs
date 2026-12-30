// Generated from the card store by `just card header`: notes go below the end marker.
//! Split the Spoils {2}{G}
//! Sorcery
//!
//! Exile up to five target permanent cards from your graveyard and separate them into two piles. An
//! opponent chooses one of those piles. Put that pile into your hand and the other into your
//! graveyard. (Piles can be empty.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplitTheSpoils
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            5,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Owned(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::Choice(ChoiceEffect::SeparateObjects {
                objects: Objects::Those,
                separator: Players::You,
                chooser: Players::EachOpponent,
                chosen_zone: Zone::Hand,
                chosen_under_chooser: false,
                other_zone: Zone::Graveyard,
            }),
        ]))])
    .card();
