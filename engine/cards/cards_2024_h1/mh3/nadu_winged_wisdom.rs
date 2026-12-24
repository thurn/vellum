// Generated from the card store by `just card header`: notes go below the end marker.
//! Nadu, Winged Wisdom {1}{G}{U}
//! Legendary Creature — Bird Wizard, 3/4
//!
//! Flying
//! Creatures you control have "Whenever this creature becomes the target of a spell or ability,
//! reveal the top card of your library. If it's a land card, put it onto the battlefield.
//! Otherwise, put it into your hand. This ability triggers only twice each turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Reveal the top card of your library. If it's a land card, put it onto the battlefield.
/// Otherwise, put it into your hand."
static REVEAL: Effect = sequence(&[
    reveal(top_of_library(&Players::You, 1)),
    if_else(
        Condition::Is(those(), land()),
        &put_onto_battlefield(&onto_battlefield_under(those(), you())),
        &return_to_hand(those()),
    ),
]);

pub static CARD: CardDef = Printed::NaduWingedWisdom
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::of(
        TriggerEvent::BecomesTargetOfSpellOrAbility,
        Subject::This,
    ))
    .triggers_twice_each_turn()
    .effect(&REVEAL)])
    .card();
