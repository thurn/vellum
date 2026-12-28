// Generated from the card store by `just card header`: notes go below the end marker.
//! Karona's Zealot {4}{W}
//! Creature — Human Cleric, 2/5
//!
//! Morph {3}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, all damage that would be dealt to it this turn is dealt to
//! target creature instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DAMAGE_TO_THIS: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(this())),
    combat: None,
};

pub static CARD: CardDef = Printed::KaronasZealot
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DAMAGE_TO_THIS,
            rewrite: Rewrite::DealtTo(target()),
            duration: Duration::EndOfTurn,
        })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{W}{W}")))])
    .card();
