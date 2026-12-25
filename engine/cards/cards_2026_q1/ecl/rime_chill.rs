// Generated from the card store by `just card header`: notes go below the end marker.
//! Rime Chill {6}{U}
//! Instant
//!
//! Vivid — This spell costs {1} less to cast for each color among permanents you control.
//! Tap up to two target creatures. Put a stun counter on each of them. (If a permanent with a stun
//! counter would become untapped, remove one from it instead.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 98cd4b00f0fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimeChill
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Distinct(
                Quality::Color,
                &permanents(Filter::Whose(&Players::You)),
            )),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::Stop])])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
