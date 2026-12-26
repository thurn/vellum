// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Apparition {1}{W}{W}
//! Creature — Kor Spirit, 2/2
//!
//! When this creature enters, exile up to one target nonland, nontoken permanent you don't control
//! with mana value 4 or less.
//! When this creature leaves the battlefield, the exiled card's owner creates an X/X blue Illusion
//! creature token, where X is the mana value of the exiled card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ILLUSION: CardDef = Token::IllusionToken
    .abilities(&[Ability::sized_by_x()])
    .card();

static EXILED: SizedTokens = SizedTokens {
    player: Players::OwnerOf(Objects::ExiledWithThis),
    token: &ILLUSION,
    count: Amount::Fixed(1),
    size: Amount::ManaValue(Objects::ExiledWithThis),
};

pub static CARD: CardDef = Printed::SkyclaveApparition
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    nonland(),
                    Filter::Not(&Filter::Token),
                    Filter::Not(&Filter::Whose(&Players::You)),
                    mana_value_at_most(4),
                ]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::CreateSizedTokens(&EXILED)),
    ])
    .card()
    .creating(&[&ILLUSION]);
