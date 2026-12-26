// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok, Nightmare Muse {3}{U}{B}
//! Legendary Planeswalker — Ashiok, loyalty 5
//!
//! +1: Create a 2/3 blue and black Nightmare creature token with "Whenever this token attacks or
//! blocks, each opponent exiles the top two cards of their library."
//! −3: Return target nonland permanent to its owner's hand, then that player exiles a card from
//! their hand.
//! −7: You may cast up to three spells from among face-up cards your opponents own from exile
//! without paying their mana costs.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ashiok, Nightmare Muse
static NIGHTMARE: CardDef = Token::NightmareToken
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) })
            .effect(&exile(top_of_library(&Players::EachOpponent, 2))),
    ])
    .card();

pub static CARD: CardDef = Printed::AshiokNightmareMuse
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &NIGHTMARE, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[
                return_to_hand(target()),
                choose(
                    its_owner(),
                    cards_in(Zone::Hand, &Players::OwnerOf(target()), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&may_cast_up_to_free(
            you(),
            Objects::All {
                zone: Zone::Exile,
                filter: Filter::All(&[
                    Filter::Owned(&Players::EachOpponent),
                    Filter::Not(&Filter::FaceDown),
                ]),
            },
            3,
        )),
    ])
    .card()
    .creating(&[&NIGHTMARE]);
