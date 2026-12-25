// Generated from the card store by `just card header`: notes go below the end marker.
//! Pine Walker {3}{G}{G}
//! Creature — Elemental, 5/5
//!
//! Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! Whenever this creature or another creature you control is turned face up, untap that creature.
// End of the generated card header.
// Provisional (unread 7af375a94ed1, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PineWalker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::Untap(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{G}")))])
    .card();
