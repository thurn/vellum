// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Sink {X}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}. If that player doesn't, they tap all lands
//! with mana abilities they control and lose all unspent mana.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Lands with mana abilities".
const MANA_LANDS: Filter = Filter::All(&[Filter::Types(Types::LAND), Filter::HasManaAbility]);

pub static CARD: CardDef = Printed::PowerSink
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_pays(&counter(target()), its_controller(), mana("{X}")),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[
                    Effect::Tap(permanents_controlled_by(
                        &Players::ControllerOf(target()),
                        MANA_LANDS,
                    )),
                    Effect::Keyword(&lose_unspent_mana(its_controller())),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Power Sink unpaid taps their lands and empties their pool")
            .interaction(&[Card::DarkRitual])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
            )
            .hand(P0, &[Card::PowerSink])
            .battlefield(P1, &[Card::Plains, Card::Plains, Card::Swamp])
            .hand(P1, &[Prop::Sorcery, Card::DarkRitual])
            .actions(&[
                THEM.casts(Prop::Sorcery),
                THEM.casts(Card::DarkRitual),
                Resolve,
                THEM.passes(),
                ME.casts(Card::PowerSink),
                ME.x(2),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Graveyard, Prop::Sorcery, 1),
                ME.controls(Prop::Vanilla, 1),
                THEM.tapped(Card::Plains, 2),
                THEM.tapped(Card::Swamp, 1),
                THEM.mana(ManaColor::Black, 0),
            ]),
        Scenario::new("Power Sink paid leaves their spell and their other lands alone")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Island, Prop::Vanilla])
            .hand(P0, &[Card::PowerSink])
            .battlefield(P1, &[Card::Plains; 4])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                THEM.casts(Prop::Sorcery),
                ME.casts(Card::PowerSink),
                ME.x(1),
                Resolve,
                THEM.yes(),
                ME.controls(Prop::Vanilla, 0),
                THEM.tapped(Card::Plains, 2),
            ]),
    ];
}
