// Generated from the card store by `just card header`: notes go below the end marker.
//! Intervene {U}
//! Instant
//!
//! Counter target spell that targets a creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Intervene
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ))
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Intervene counters a spell that targets your creature")
                .at(2, P1, TurnStep::PrecombatMain)
                .hand(P0, &[Card::Intervene])
                .battlefield(P0, &[Card::Island, Prop::Vanilla])
                .hand(P1, &[Prop::Sorcery])
                .battlefield(P1, &[Card::Plains])
                .actions(&[
                    THEM.casts(Prop::Sorcery),
                    ME.casts(Card::Intervene),
                    ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                    THEM.has(Zone::Graveyard, Prop::Sorcery, 1),
                    stack(0),
                ]),
        ];
}
