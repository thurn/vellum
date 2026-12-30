// Generated from the card store by `just card header`: notes go below the end marker.
//! Livio, Oathsworn Sentinel {1}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! {1}{W}: Choose another target creature. Its controller may exile it with an aegis counter on it.
//! {2}{W}, {T}: Return all exiled cards with aegis counters on them to the battlefield under their
//! owners' control.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AEGIS_CARDS: Objects = Objects::All {
    zone: Zone::Exile,
    filter: with_counter(CounterKind::Aegis),
};

pub static CARD: CardDef = Printed::LivioOathswornSentinel
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::creature().other())
            .effect(&may(
                Players::ControllerOf(target()),
                &sequence(&[
                    exile(target()),
                    add_counters(those(), CounterKind::Aegis, 1),
                ]),
            )),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP])).effect(
            &put_onto_battlefield(const { &onto_battlefield(AEGIS_CARDS) }),
        ),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an exiled creature returns under its owner's control")
                .battlefield(
                    P0,
                    &[
                        Card::LivioOathswornSentinel,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .at(3, P0, TurnStep::PrecombatMain)
                .actions(&[
                    ME.activates(Card::LivioOathswornSentinel, 0),
                    Resolve,
                    THEM.yes(),
                    THEM.controls(Prop::GreenCreature, 0),
                    ME.activates(Card::LivioOathswornSentinel, 1),
                    Resolve,
                    THEM.controls(Prop::GreenCreature, 1),
                ]),
        ];
}
