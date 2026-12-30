// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Storm {4}{G}{G}
//! Sorcery
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game.
//! Reveal cards from the top of your library until you reveal a nonland permanent card. You may put
//! that card onto the battlefield. Then put all cards revealed this way that weren't put onto the
//! battlefield on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Not(&Filter::Types(Types::LAND)),
]);

pub static CARD: CardDef = Printed::GenesisStorm
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::CopySpell {
                spells: this(),
                count: Amount::CommanderCasts(you()),
                except: None,
                new_targets: false,
                controller: you(),
            }),
        Ability::spell().effect(&sequence(&[
            reveal_until(you(), NONLAND_PERMANENT),
            may(
                you(),
                &put_onto_battlefield(&onto_battlefield_under(Objects::LastOfThose, you())),
            ),
            put_into_library(
                Objects::RevealedBy(&Players::You),
                LibraryPosition::BottomRandom,
            ),
        ])),
    ])
    .card();
