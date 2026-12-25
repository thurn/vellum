// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeering Instigator {1}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! Morph {2}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, if it's your turn, gain control of another target creature
//! until end of turn. Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (unread d46e9e55be17, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeeringInstigator
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .only_if(&Condition::TurnOf(Players::You))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{R}")))])
    .card();
