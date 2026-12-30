// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in the Woods {3}{G}{G}
//! Enchantment
//!
//! Whenever a creature attacks you or a planeswalker you control, reveal the top card of your
//! library. If it's a Forest card, remove that creature from combat. Then put the revealed card on
//! the bottom of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ATTACKS_YOU: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::LostInTheWoods
    .abilities(&[Ability::triggered(&ATTACKS_YOU).effect(&sequence(&[
        reveal(top_of_library(&Players::You, 1)),
        if_then(
            Condition::Is(those(), Filter::Subtype(Subtype::Forest)),
            &Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                Objects::TriggeredOn,
            ))),
        ),
        put_into_library(top_of_library(&Players::You, 1), LibraryPosition::Bottom),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
