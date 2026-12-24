// Generated from the card store by `just card header`: notes go below the end marker.
//! Oildeep Gearhulk {U}{U}{B}{B}
//! Artifact Creature — Construct, 4/4
//!
//! Lifelink, ward {1}
//! When this creature enters, look at target player's hand. You may choose a card from it. If you
//! do, that player discards that card, then draws a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OildeepGearhulk
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                look_at(you(), hand_of(&target_player())),
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Graveyard, Place::None),
                ),
                if_then(
                    if_you_do(),
                    &sequence(&[discard_cards(those()), draw(target_player(), 1)]),
                ),
            ])),
    ])
    .card();
