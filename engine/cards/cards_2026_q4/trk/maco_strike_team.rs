// Generated from the card store by `just card header`: notes go below the end marker.
//! MACO Strike Team {G}
//! Creature — Human Soldier, 2/1
//!
//! Whenever a creature you control becomes the target of a spell or ability an opponent controls,
//! create a tapped 1/1 red Officer creature token.
// End of the generated card header.
// Provisional (unread 7f1570fe498f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: MACO Strike Team
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.whose(Players::EachOpponent);
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::MacoStrikeTeam
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tapped_tokens(you(), &OFFICER, 1))])
    .card()
    .creating(&[&OFFICER]);
