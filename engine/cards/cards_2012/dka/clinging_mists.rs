// Generated from the card store by `just card header`: notes go below the end marker.
//! Clinging Mists {2}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn.
//! Fateful hour — If you have 5 or less life, tap all attacking creatures. Those creatures don't
//! untap during their controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
]));

pub static CARD: CardDef = Printed::ClingingMists
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
        if_then(
            Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            ),
            &sequence(&[Effect::Tap(ATTACKERS), skip_next_untap(ATTACKERS)]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::last(0, "Fateful hour")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // At 5 life the second paragraph applies: the attacker is still tapped after its
        // controller's next untap step.
        Scenario::new("At 5 life an attacker stays tapped through its next untap step")
            .life(P0, 5)
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Prop::Vanilla],
            )
            .hand(P0, &[Card::ClingingMists])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.casts(Card::ClingingMists),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.tapped(Prop::Vanilla, 1),
            ]),
    ];
}
