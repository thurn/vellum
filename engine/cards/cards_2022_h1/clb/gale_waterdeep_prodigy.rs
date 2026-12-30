// Generated from the card store by `just card header`: notes go below the end marker.
//! Gale, Waterdeep Prodigy {2}{U}
//! Legendary Creature — Human Wizard, 1/3
//!
//! Whenever you cast an instant or sorcery spell from your hand, you may cast up to one target card
//! of the other type from your graveyard. If a spell cast from your graveyard this way would be put
//! into your graveyard, exile it instead.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OF_THE_OTHER_TYPE: TargetSpec =
    TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Whose(&Players::You))
        .of_the_other_type(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::GaleWaterdeepProdigy
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            instant_or_sorcery(),
            Zone::Hand,
        ))
        .target(&OF_THE_OTHER_TYPE)
        .effect(&may_cast_on(
            you(),
            target(),
            &CastTerms::PLAIN.exiled_instead(),
        )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
