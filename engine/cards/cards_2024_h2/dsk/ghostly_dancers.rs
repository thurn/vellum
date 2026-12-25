// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Dancers {3}{W}{W}
//! Creature — Spirit, 2/5
//!
//! Flying
//! When this creature enters, return an enchantment card from your graveyard to your hand or unlock
//! a locked door of a Room you control.
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, create
//! a 3/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

// Token printings as made by: Ghostly Dancers
static SPIRIT: CardDef = Token::SpiritTokenW31.keywords(Keywords::FLYING).card();

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

const ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::ENCHANTMENT),
);

const ROOMS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Room), yours()]));

pub static CARD: CardDef = Printed::GhostlyDancers
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&one_of(&[
            sequence(&[
                choose(
                    you(),
                    ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD,
                    Prompt::new(Purpose::Choose).most(1),
                ),
                return_to_hand(those()),
            ]),
            unlock_a_door(ROOMS_YOU_CONTROL),
        ])),
        Ability::triggered(&EERIE).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Eerie")])
    .card()
    .creating(&[&SPIRIT]);
