// Generated from the card store by `just card header`: notes go below the end marker.
//! Sister Hospitaller {4}{W}{B}
//! Creature — Human Cleric, 3/2
//!
//! Medicus Ministorum — When this creature enters, return target creature card from your graveyard
//! to the battlefield. You gain life equal to its mana value.
// End of the generated card header.
// Provisional (unread e9fc41364d36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SisterHospitaller
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Medicus Ministorum")])
    .card();
