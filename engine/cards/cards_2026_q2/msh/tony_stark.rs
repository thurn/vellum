// Generated from the card store by `just card header`: notes go below the end marker.
//! Tony Stark {1}{U}
//! Legendary Creature — Human Artificer Hero, 1/3
//!
//! {1}, {T}: Look at the top four cards of your library. You may reveal an artifact card from among
//! them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! {4}{U}{R}: Transform Tony Stark. Activate only as a sorcery.
//!
//! The Invincible Iron Man {4}{U}{R}
//! Legendary Artifact Creature — Human Hero, 5/5
//!
//! Flying, haste
//! At the beginning of combat on your turn, you may put an artifact card from your hand onto the
//! battlefield. If it's an Equipment, attach it to The Invincible Iron Man.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TonyStark,
    PrintedShape::TonyStark,
    &[
        Printed::TonyStark.abilities(&[
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&dig(
                you(),
                4,
                Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
                LibraryOrder::Random,
            )),
            Ability::activated(Cost::mana(mana("{4}{U}{R}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::TheInvincibleIronMan
            .keywords(Keywords::FLYING.union(Keywords::HASTE))
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::BeginningOfCombat,
                Players::You,
            ))
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::ARTIFACT)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
                if_then(
                    Condition::Is(those(), Filter::Subtype(Subtype::Equipment)),
                    &attach(those(), this()),
                ),
            ]))]),
    ],
);
