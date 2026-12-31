// Generated from the card store by `just card header`: notes go below the end marker.
//! Mob Rule {4}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Gain control of all creatures with power 4 or greater until end of turn. Untap those
//! creatures. They gain haste until end of turn.
//! • Gain control of all creatures with power 3 or less until end of turn. Untap those creatures.
//! They gain haste until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Untap those creatures": the ones just taken, whatever power each has under its new controller.
const UNTAP_THEM: Effect = Effect::Untap(those());

const THEY_GAIN_HASTE: Effect = modify(
    those(),
    &[Modification::AddKeywords(Keywords::HASTE)],
    Duration::EndOfTurn,
);

/// "Gain control of all [creatures] until end of turn."
const fn take(creatures: Objects) -> Effect {
    modify(creatures, &[Modification::Control], Duration::EndOfTurn)
}

const STRONG: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    power_at_least(4),
]));

const WEAK: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    power_at_most(3),
]));

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&sequence(&[take(STRONG), UNTAP_THEM, THEY_GAIN_HASTE]), &[]),
    Mode::new(&sequence(&[take(WEAK), UNTAP_THEM, THEY_GAIN_HASTE]), &[]),
]);

pub static CARD: CardDef = Printed::MobRule.abilities(&[Ability::modal(&MODES)]).card();
