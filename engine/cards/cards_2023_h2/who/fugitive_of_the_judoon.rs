// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugitive of the Judoon {4}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 white Human creature token with ward {2} and a 4/4 white Alien Rhino creature
//! token.
//! II — Investigate.
//! III — You may exile a Human you control and an artifact you control. If you do, search your
//! library for a Doctor card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

// Token printings as made by: Fugitive of the Judoon
static HUMAN: CardDef = Token::HumanToken
    .abilities(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
static RHINO: CardDef = Token::AlienRhinoToken.card();

pub static CARD: CardDef = Printed::FugitiveOfTheJudoon
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens_together(you(), &[(&HUMAN, 1), (&RHINO, 1)])),
        Ability::chapter(2).effect(&investigate()),
        Ability::chapter(3).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ExilePair(
                Filter::Subtype(Subtype::Human),
                Filter::Types(Types::ARTIFACT),
            )),
            if_then(
                Condition::Did,
                &search(
                    you(),
                    Filter::Subtype(Subtype::Doctor),
                    Found::OntoBattlefield,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&HUMAN, &RHINO, &crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
