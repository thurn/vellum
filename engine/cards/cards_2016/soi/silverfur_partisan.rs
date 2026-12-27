// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverfur Partisan {2}{G}
//! Creature — Wolf Warrior, 2/2
//!
//! Trample
//! Whenever a Wolf or Werewolf you control becomes the target of an instant or sorcery spell,
//! create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Wolf or Werewolf you control".
const PACK: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Wolf),
        Filter::Subtype(Subtype::Werewolf),
    ]),
    Filter::Whose(&Players::You),
]);
/// "An instant or sorcery spell".
const INSTANT_OR_SORCERY: Filter = instant_or_sorcery();

static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::SilverfurPartisan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::becomes_target_of_spell(
        vellum_card::Subject::A(PACK),
        &INSTANT_OR_SORCERY,
    ))
    .effect(&create_tokens(you(), &WOLF, 1))])
    .card()
    .creating(&[&WOLF]);
