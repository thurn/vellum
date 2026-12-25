// Generated from the card store by `just card header`: notes go below the end marker.
//! King of the Oathbreakers {2}{W}{B}
//! Legendary Creature — Spirit Noble, 3/3
//!
//! Flying
//! Whenever King of the Oathbreakers or another Spirit you control becomes the target of a spell,
//! it phases out. (Treat it and anything attached to it as though they don't exist until your next
//! turn.)
//! Whenever King of the Oathbreakers or another Spirit you control phases in, create a tapped 1/1
//! white Spirit creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

const THIS_OR_ANOTHER_SPIRIT: Subject =
    Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Spirit), yours()]));

pub static CARD: CardDef = Printed::KingOfTheOathbreakers
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::BecomesTargetOfSpellPermanent,
            THIS_OR_ANOTHER_SPIRIT,
        ))
        .effect(&phase_out(Objects::TriggeredOn)),
        Ability::triggered(&Trigger::of(TriggerEvent::PhasesIn, THIS_OR_ANOTHER_SPIRIT))
            .effect(&create_tapped_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
