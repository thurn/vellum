// Generated from the card store by `just card header`: notes go below the end marker.
//! Empyrial Storm {4}{W}{W}
//! Sorcery
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game.
//! Create a 4/4 white Angel creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EmpyrialStorm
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
        Ability::spell().effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&ANGEL]);
