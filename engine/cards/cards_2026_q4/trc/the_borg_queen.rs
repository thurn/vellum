// Generated from the card store by `just card header`: notes go below the end marker.
//! The Borg Queen {4}{W}{U}{B}
//! Legendary Artifact Creature — Borg Noble, 4/4
//!
//! Artifact creatures you control get +2/+2.
//! Whenever The Borg Queen enters or attacks, target opponent exiles cards from the top of their
//! library until they exile a creature card. Assimilate that card. They put the rest on the bottom
//! in a random order. (To assimilate a card, put it onto the battlefield under your control with a
//! +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::TheBorgQueen
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::ExileUntil {
                    player: target_player(),
                    matching: ExileMatch::Card {
                        filter: Filter::Types(Types::CREATURE),
                        below: None,
                    },
                    when_found: &assimilate(those()),
                },
                put_into_library(those(), LibraryPosition::BottomRandom),
            ])),
    ])
    .card();
