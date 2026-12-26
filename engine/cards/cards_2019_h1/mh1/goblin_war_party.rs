// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Party {3}{R}
//! Sorcery
//!
//! Choose one —
//! • Create three 1/1 red Goblin creature tokens.
//! • Creatures you control get +1/+1 and gain haste until end of turn.
//! Entwine {2}{R} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Goblin War Party
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinWarParty
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &GOBLIN, 3), &[]),
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&GOBLIN]);
