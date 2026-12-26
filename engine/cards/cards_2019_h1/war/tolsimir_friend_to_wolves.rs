// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolsimir, Friend to Wolves {2}{G}{G}{W}
//! Legendary Creature — Elf Scout, 3/3
//!
//! When Tolsimir enters, create Voja, Friend to Elves, a legendary 3/3 green and white Wolf
//! creature token.
//! Whenever a Wolf you control enters, you gain 3 life and that creature fights up to one target
//! creature you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Tolsimir, Friend to Wolves
static VOJA_FRIEND_TO_ELVES: CardDef = Token::VojaFriendToElves.card();

pub static CARD: CardDef = Printed::TolsimirFriendToWolves
    .abilities(&[
        when_enters(&create_tokens(you(), &VOJA_FRIEND_TO_ELVES, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Wolf), yours()])),
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&yours())]),
        ))
        .effect(&sequence(&[
            gain_life(you(), 3),
            fight(that_card(), target()),
        ])),
    ])
    .card()
    .creating(&[&VOJA_FRIEND_TO_ELVES]);
