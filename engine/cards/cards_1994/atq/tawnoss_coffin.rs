// Generated from the card store by `just card header`: notes go below the end marker.
//! Tawnos's Coffin {4}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {3}, {T}: Exile target creature and all Auras attached to it. Note the number and kind of
//! counters that were on that creature. When this artifact leaves the battlefield or becomes
//! untapped, return that exiled card to the battlefield under its owner's control tapped with the
//! noted number and kind of counters on it. If you do, return the other exiled cards to the
//! battlefield under their owner's control attached to that permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TawnossCoffin
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Bring(Bring::ExileNoting(Objects::And(
                    &target(),
                    &permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::AttachedTo(&target()),
                    ])),
                ))),
                delay_with(2, Objects::And(&target(), &Objects::Those)),
            ])),
        Ability::triggered(&Trigger::NEXT_UNTAPPED_OR_LEFT).effect(&sequence(&[
            Effect::Bring(Bring::ReturnNoted(&PutOnto {
                tapped: true,
                ..onto_battlefield(first_carried())
            })),
            if_then(
                if_you_do(),
                &put_onto_attached(
                    &onto_battlefield(other_carried()),
                    &Filter::OneOf(&Objects::Those),
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COFFIN: &str = Card::TawnossCoffin;
    const PLAINS: &str = Card::Plains;
    const THEIRS: &str = Prop::Vanilla;

    /// P0 has Tawnos's Coffin and the mana for its ability.
    const fn coffin(name: &'static str) -> Scenario {
        Scenario::new(name)
            .library(P0, &[PLAINS; 6])
            .library(P1, &[PLAINS; 6])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // A ruling: "The creature returns to the battlefield tapped."
        coffin("the creature returns tapped with its counters as the Coffin untaps")
            .battlefield(P0, &[COFFIN, PLAINS, PLAINS, PLAINS])
            .permanents(
                P1,
                &[Permanent::new(THEIRS).counters(CounterKind::PlusOne, 2)],
            )
            .actions(&[
                ME.activates(COFFIN, 1),
                Resolve,
                THEM.has(Zone::Exile, THEIRS, 1),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(COFFIN, 0),
                stack(1),
                Resolve,
                THEM.tapped(THEIRS, 1),
                THEM.counters(THEIRS, CounterKind::PlusOne, 2),
            ]),
        coffin("the creature stays in exile while the Coffin stays tapped")
            .battlefield(P0, &[COFFIN, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[THEIRS])
            .actions(&[
                ME.activates(COFFIN, 1),
                Resolve,
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(COFFIN),
                ME.tapped(COFFIN, 1),
                stack(0),
                THEM.has(Zone::Exile, THEIRS, 1),
            ]),
        coffin("an Aura on the creature is exiled and returns attached to it")
            .interaction(&[Card::HolyStrength, Card::Disenchant])
            .battlefield(P0, &[COFFIN, PLAINS, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[Card::HolyStrength])
            .battlefield(P1, &[THEIRS, PLAINS, PLAINS])
            .hand(P1, &[Card::Disenchant])
            .actions(&[
                ME.casts(Card::HolyStrength),
                Resolve,
                ME.activates(COFFIN, 1),
                Resolve,
                THEM.has(Zone::Exile, THEIRS, 1),
                ME.has(Zone::Exile, Card::HolyStrength, 1),
                ME.passes(),
                THEM.casts(Card::Disenchant),
                stack(1),
                Resolve,
                THEM.tapped(THEIRS, 1),
                ME.controls(Card::HolyStrength, 1),
                THEM.pt(THEIRS, 3, 3),
            ]),
        // A ruling: "If Tawnos's Coffin leaves the battlefield before its ability has resolved, it will
        // exile the targeted creature forever, since its delayed triggered ability will never trigger."
        coffin("the creature stays in exile if the Coffin left before its ability resolved")
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[COFFIN, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[THEIRS, PLAINS, PLAINS])
            .hand(P1, &[Card::Disenchant])
            .actions(&[
                ME.activates(COFFIN, 1),
                THEM.casts(Card::Disenchant),
                Resolve,
                stack(0),
                THEM.has(Zone::Exile, THEIRS, 1),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.has(Zone::Exile, THEIRS, 1),
            ]),
        // The first trigger waits on the stack while the Coffin exiles another creature. It returns
        // only the first.
        coffin("a Coffin used again before the first trigger resolves returns one creature then")
            .interaction(&[Card::Twiddle])
            .battlefield(
                P0,
                &[
                    COFFIN,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Twiddle])
            .battlefield(P1, &[THEIRS, Prop::Flier])
            .actions(&[
                ME.activates(COFFIN, 1),
                ME.targets(THEIRS),
                Resolve,
                ME.casts(Card::Twiddle),
                ME.targets(COFFIN),
                Resolve,
                ME.yes(),
                stack(1),
                ME.activates(COFFIN, 1),
                Resolve,
                THEM.has(Zone::Exile, Prop::Flier, 1),
                THEM.has(Zone::Exile, THEIRS, 1),
                Resolve,
                THEM.controls(THEIRS, 1),
                THEM.has(Zone::Exile, Prop::Flier, 1),
                ME.tapped(COFFIN, 1),
                stack(0),
            ]),
    ];
}
