// Generated from the card store by `just card header`: notes go below the end marker.
//! Boromir, Warden of the Tower {2}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Vigilance
//! Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell.
//! Sacrifice Boromir: Creatures you control gain indestructible until end of turn. The Ring tempts
//! you.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoromirWardenOfTheTower
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&counter(Objects::TriggeredOn)),
        Ability::activated(Cost::part(&CostPart::SACRIFICE)).effect(&sequence(&[
            modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            ring_tempts(you()),
        ])),
    ])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOROMIR: &str = Card::BoromirWardenOfTheTower;

    /// The opponent's turn: P0 has Boromir and a creature, and P1 holds creatures and Omniscience
    /// for casting without paying.
    const fn on_their_turn(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BOROMIR])
            .battlefield(P1, &[Card::Island, Card::Island])
    }

    /// P1 casts `card` without paying its mana cost, as Omniscience lets them.
    const fn free(card: &'static str) -> Action {
        Action::Cast {
            player: P1,
            card,
            face: FaceIx::FRONT,
            costs: Castings::FREE,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        on_their_turn("A spell cast by paying mana is not countered")
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
            ]),
        on_their_turn("A spell cast without paying its mana cost is countered")
            .interaction(&[Card::Omniscience])
            .battlefield(P1, &[Card::Omniscience])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                free(Prop::Vanilla),
                stack(2),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        on_their_turn("A spell with mana cost {0} cast for nothing is countered")
            .hand(P1, &[Prop::ColorlessCreature])
            .actions(&[
                THEM.casts(Prop::ColorlessCreature),
                stack(2),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
                THEM.controls(Prop::ColorlessCreature, 0),
            ]),
        // Boromir is sacrificed as the cost, so it can't be the Ring-bearer: the other creature
        // is the only candidate and is chosen for P0.
        Scenario::new("Sacrificing Boromir makes another creature the Ring-bearer")
            .battlefield(P0, &[BOROMIR, Prop::Vanilla])
            .actions(&[
                ME.activates(BOROMIR, 1),
                Resolve,
                ME.has(Zone::Graveyard, BOROMIR, 1),
                ME.ring_level(1),
                ME.ring_bearer(Some(Prop::Vanilla)),
            ]),
        Scenario::new("The Ring tempts a player it has tempted before, to level 2")
            .battlefield(P0, &[BOROMIR, Prop::Vanilla])
            .ring_level(P0, 1)
            .actions(&[
                ME.activates(BOROMIR, 1),
                Resolve,
                ME.ring_level(2),
                ME.ring_bearer(Some(Prop::Vanilla)),
            ]),
    ];
}
