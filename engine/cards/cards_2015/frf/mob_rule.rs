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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("mob rule takes and untaps only the creatures of small power")
                .interaction(&[
                    "Plateau",
                    "Smog Elemental",
                    "Bond of Discipline",
                    "Merfolk Sovereign",
                    "Merfolk of the Pearl Trident",
                    "Coral Merfolk",
                    "Coral Commando",
                    "Serra Angel",
                    "Vizzerdrix",
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Plateau",
                        "Smog Elemental",
                    ],
                )
                .hand(P0, &["Mob Rule", "Bond of Discipline"])
                .library(P0, &["Island"; 20])
                .battlefield(
                    P1,
                    &[
                        "Merfolk Sovereign",
                        "Merfolk of the Pearl Trident",
                        "Coral Merfolk",
                        "Coral Commando",
                        "Serra Angel",
                        "Vizzerdrix",
                    ],
                )
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, "Bond of Discipline"),
                    Action::pass(P1),
                    Action::cast(P0, "Mob Rule"),
                    Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 1 }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Smog Elemental",
                        token: false,
                        power: 3,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Merfolk Sovereign",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Merfolk of the Pearl Trident",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Coral Merfolk",
                        token: false,
                        power: 3,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Coral Commando",
                        token: false,
                        power: 3,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: "Coral Commando",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Serra Angel",
                        token: false,
                        power: 4,
                        toughness: 4,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Serra Angel",
                        count: 0,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Vizzerdrix",
                        token: false,
                        power: 6,
                        toughness: 6,
                    }),
                ]),
        ];
}
