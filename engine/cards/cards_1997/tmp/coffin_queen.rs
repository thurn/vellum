// Generated from the card store by `just card header`: notes go below the end marker.
//! Coffin Queen {2}{B}
//! Creature — Zombie Wizard, 1/1
//!
//! You may choose not to untap this creature during your untap step.
//! {2}{B}, {T}: Put target creature card from a graveyard onto the battlefield under your control.
//! When this creature becomes untapped or you lose control of this creature, exile that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoffinQueen
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                put_onto_battlefield(&onto_battlefield_under(target(), Players::You)),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::NEXT_UNTAPPED_OR_LOST).effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const QUEEN: &str = Card::CoffinQueen;
    const SWAMP: &str = Card::Swamp;
    const THEIRS: &str = Prop::Vanilla;

    /// P0 has Coffin Queen and the mana for its ability, with a creature card in P1's graveyard.
    const fn queen(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[QUEEN, SWAMP, SWAMP, SWAMP])
            .graveyard(P1, &[THEIRS])
            .library(P0, &[SWAMP; 6])
            .library(P1, &[SWAMP; 6])
    }

    pub const SCENARIOS: &[Scenario] = &[
        queen("the creature stays while Coffin Queen stays tapped, and is exiled as it untaps")
            .actions(&[
                ME.activates(QUEEN, 1),
                Resolve,
                ME.controls(THEIRS, 1),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(QUEEN),
                ME.tapped(QUEEN, 1),
                ME.controls(THEIRS, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(QUEEN, 0),
                stack(1),
                Resolve,
                ME.controls(THEIRS, 0),
                THEM.has(Zone::Exile, THEIRS, 1),
            ]),
        // P1 has Coffin Queen: "you" is its controller, and the creature card is in P0's graveyard.
        Scenario::new("an opponent's Coffin Queen dies and the creature it returned is exiled")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[QUEEN, SWAMP, SWAMP, SWAMP])
            .battlefield(P0, &[Card::Mountain])
            .graveyard(P0, &[THEIRS])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                THEM.activates(QUEEN, 1),
                Resolve,
                THEM.controls(THEIRS, 1),
                THEM.passes(),
                ME.casts(Card::LightningBolt),
                ME.targets(QUEEN),
                Resolve,
                THEM.controls(QUEEN, 0),
                THEM.controls(THEIRS, 0),
                ME.has(Zone::Exile, THEIRS, 1),
            ]),
        // Losing control of Coffin Queen while it stays on the battlefield.
        queen("the creature is exiled as another player gains control of Coffin Queen")
            .interaction(&[Card::ControlMagic])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Card::ControlMagic])
            .actions(&[
                ME.activates(QUEEN, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ControlMagic),
                THEM.targets(QUEEN),
                Resolve,
                THEM.controls(QUEEN, 1),
                stack(1),
                Resolve,
                ME.controls(THEIRS, 0),
                THEM.has(Zone::Exile, THEIRS, 1),
            ]),
        // A ruling: "If Coffin Queen leaves the battlefield before its ability resolves, the delayed
        // trigger condition can never be fulfilled, so the creature will not be exiled."
        queen("the creature stays if Coffin Queen left before its ability resolved")
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.activates(QUEEN, 1),
                THEM.casts(Card::LightningBolt),
                THEM.targets(QUEEN),
                Resolve,
                stack(0),
                ME.controls(QUEEN, 0),
                ME.controls(THEIRS, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(THEIRS, 1),
            ]),
        // The same ruling: "If Coffin Queen is untapped when its ability resolves, the creature will
        // not be exiled until the next time Coffin Queen becomes untapped."
        queen("a Coffin Queen untapped in response waits for the next time it becomes untapped")
            .interaction(&[Card::Twiddle])
            .battlefield(
                P0,
                &[
                    QUEEN,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Twiddle, Card::Twiddle])
            .actions(&[
                ME.activates(QUEEN, 1),
                ME.casts(Card::Twiddle),
                ME.targets(QUEEN),
                Resolve,
                ME.yes(),
                ME.tapped(QUEEN, 0),
                Resolve,
                stack(0),
                ME.controls(THEIRS, 1),
                ME.casts(Card::Twiddle),
                ME.targets(QUEEN),
                Resolve,
                ME.yes(),
                ME.tapped(QUEEN, 1),
                stack(0),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                stack(1),
                Resolve,
                THEM.has(Zone::Exile, THEIRS, 1),
            ]),
        // A ruling: "If the creature put onto the battlefield leaves the battlefield, the tracking
        // effect ends".
        queen("nothing triggers once the returned creature has left the battlefield")
            .interaction(&[Card::Unsummon])
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.activates(QUEEN, 1),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Unsummon),
                THEM.targets(THEIRS),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(QUEEN, 0),
                stack(0),
                THEM.has(Zone::Hand, THEIRS, 1),
            ]),
        // A ruling: "If the creature put onto the battlefield phases out, the tracking effect continues
        // when it phases back in if the Coffin Queen is still on the battlefield."
        queen("the creature is still exiled after it phased out and in")
            .interaction(&[Card::SlipOutTheBack])
            .battlefield(P0, &[QUEEN, SWAMP, SWAMP, SWAMP, Card::Island])
            .hand(P0, &[Card::SlipOutTheBack])
            .actions(&[
                ME.activates(QUEEN, 1),
                Resolve,
                ME.casts(Card::SlipOutTheBack),
                ME.targets(THEIRS),
                Resolve,
                ME.controls(THEIRS, 0),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(QUEEN, 0),
                stack(1),
                ME.controls(THEIRS, 1),
                Resolve,
                THEM.has(Zone::Exile, THEIRS, 1),
            ]),
        // Each of two watches itself alone.
        Scenario::new("each of two Coffin Queens exiles only the creature it returned")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    QUEEN,
                    QUEEN,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    Card::Mountain,
                ],
            )
            .graveyard(P1, &[THEIRS, Prop::Flier])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(QUEEN, 1),
                ME.targets(THEIRS),
                Resolve,
                ME.activates(QUEEN, 1),
                Resolve,
                ME.controls(THEIRS, 1),
                ME.controls(Prop::Flier, 1),
                ME.casts(Card::LightningBolt),
                ME.targets(QUEEN),
                Resolve,
                stack(1),
                Resolve,
                ME.controls(QUEEN, 1),
                THEM.has_cards(Zone::Exile, 1),
            ]),
    ];
}
