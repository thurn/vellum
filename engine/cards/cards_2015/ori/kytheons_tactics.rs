// Generated from the card store by `just card header`: notes go below the end marker.
//! Kytheon's Tactics {1}{W}{W}
//! Sorcery
//!
//! Creatures you control get +2/+1 until end of turn.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, those
//! creatures also gain vigilance until end of turn. (Attacking doesn't cause them to tap.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KytheonsTactics
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KYTHEON: &str = Card::KytheonsTactics;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with spell mastery the creatures have vigilance")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla],
            )
            .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
            .hand(P0, &[KYTHEON])
            .actions(&[
                ME.casts(KYTHEON),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("with one instant in the graveyard the creatures tap to attack")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla],
            )
            .graveyard(P0, &[Prop::Instant])
            .hand(P0, &[KYTHEON])
            .actions(&[
                ME.casts(KYTHEON),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.tapped(Prop::Vanilla, 1),
            ]),
    ];
}
