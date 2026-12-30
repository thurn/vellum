// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnostro, Voice of the Crags {1}{U}{R}{W}
//! Legendary Creature — Chimera, 3/3
//!
//! {T}: Choose one. X is the number of spells you've cast this turn.
//! • Scry X.
//! • Gnostro deals X damage to target creature.
//! • You gain X life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of spells you've cast this turn.
const SPELLS: Amount = Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn);

pub static CARD: CardDef = Printed::GnostroVoiceOfTheCrags
    .abilities(&[Ability::activated_modal(
        Cost::of_parts(&[CostPart::TAP]),
        &Modal::choose_one(&[
            Mode::new(
                &Effect::Scry {
                    player: you(),
                    count: SPELLS,
                },
                &[],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: SPELLS,
                },
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &Effect::GainLife {
                    player: you(),
                    amount: SPELLS,
                },
                &[],
            ),
        ]),
    )
    .where_x()])
    .card();
