// Generated from the card store by `just card header`: notes go below the end marker.
//! Forensic Researcher {2}{U}
//! Creature — Merfolk Detective, 1/3
//!
//! {T}: Untap another target permanent you control.
//! {T}, Collect evidence 3: Tap target creature you don't control. (To collect evidence 3, exile
//! cards with total mana value 3 or greater from your graveyard.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForensicResearcher
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP]))
            .target(&TargetSpec::permanent(yours()).other())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::collect_evidence(3)],
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ])))
        .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESEARCHER: &str = Card::ForensicResearcher;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Forensic Researcher untaps another permanent you control")
            .permanents(
                P0,
                &[
                    Permanent::new(RESEARCHER),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .actions(&[
                ME.activates(RESEARCHER, 0),
                Resolve,
                ME.tapped(RESEARCHER, 1),
                ME.tapped(Card::Island, 0),
            ]),
        Scenario::new("Forensic Researcher taps an opponent's creature with a 3-drop exiled")
            .battlefield(P0, &[RESEARCHER])
            .graveyard(P0, &[Prop::Flier])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(RESEARCHER, 1),
                Resolve,
                ME.tapped(RESEARCHER, 1),
                ME.has(Zone::Exile, Prop::Flier, 1),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Forensic Researcher exiles two cards totaling mana value 3")
            .battlefield(P0, &[RESEARCHER])
            .graveyard(P0, &[Prop::Artifact, Prop::Artifact, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(RESEARCHER, 1),
                ME.done_picking(),
                Resolve,
                ME.has(Zone::Exile, Prop::Artifact, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Forensic Researcher cannot collect evidence from a graveyard of lands")
            .battlefield(P0, &[RESEARCHER])
            .graveyard(P0, &[Card::Island; 4])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.can_activate(RESEARCHER, false),
            ]),
    ];
}
