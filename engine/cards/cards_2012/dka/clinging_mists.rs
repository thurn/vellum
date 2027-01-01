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
        Scenario::new(
            "Clinging Mists taps attacking creatures and keeps them tapped at fateful hour",
        )
        .interaction(&[Card::AbbeyGriffin])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .life(P0, 5)
        .battlefield(
            P0,
            &[Card::AbbeyGriffin, Card::Forest, Card::Forest, Card::Forest],
        )
        .hand(P0, &[Card::ClingingMists])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Attacker, Card::AbbeyGriffin),
            Action::pass(P0),
            Action::cast(P0, Card::ClingingMists),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 5,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: Card::AbbeyGriffin,
                count: 1,
            }),
        ]),
        Scenario::new("Clinging Mists keeps attackers tapped when fateful hour applies")
            .interaction(&[Card::AbbeyGriffin, Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .life(P0, 5)
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[Card::ClingingMists])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Mountain, Card::AbbeyGriffin])
            .hand(P1, &[Card::LightningBolt])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::choose(P1, DecisionKind::Attacker, Card::AbbeyGriffin),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, Card::ClingingMists),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, Card::LightningBolt),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 6,
                    step: TurnStep::Draw,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 2,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::AbbeyGriffin,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::LightningBolt),
                    count: 1,
                }),
            ]),
    ];
}
