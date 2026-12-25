// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalier of Dawn {2}{W}{W}{W}
//! Creature — Elemental Knight, 4/6
//!
//! Vigilance
//! When this creature enters, destroy up to one target nonland permanent. Its controller creates a
//! 3/3 colorless Golem artifact creature token.
//! When this creature dies, return target artifact or enchantment card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 2271b187ab66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cavalier of Dawn
static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = Printed::CavalierOfDawn
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[
                destroy(target()),
                create_tokens(controller_of(nth_target(0)), &GOLEM, 1),
            ])),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card()
    .creating(&[&GOLEM]);
