// Generated from the card store by `just card header`: notes go below the end marker.
//! Kosei, Penitent Warlord {1}{G}{G}
//! Legendary Creature — Ogre Samurai, 0/5
//!
//! As long as Kosei is enchanted, equipped, and has a counter on it, Kosei has "Whenever Kosei
//! deals combat damage to an opponent, you draw that many cards and Kosei deals that much damage to
//! each other opponent."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EACH_OTHER_OPPONENT: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::KoseiPenitentWarlord
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::All(&[
            Condition::Is(Objects::This, Filter::Enchanted { ours: false }),
            Condition::Is(Objects::This, Filter::Equipped),
            Condition::Is(Objects::This, Filter::WithCounter(None)),
        ])),
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(
        &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent),
    )
    .effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Carried,
        },
        Effect::DealDamage {
            to: Recipients::Players(EACH_OTHER_OPPONENT),
            amount: Amount::Carried,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "An enchanted, equipped Kosei with a counter draws and damages the other opponent",
        )
        .seats(3)
        .interaction(&[Card::Bonesplitter, Card::Rancor])
        .permanents(
            P0,
            &[Permanent::new(Card::KoseiPenitentWarlord).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P0, &[Card::Bonesplitter, Card::Forest, Card::Forest])
        .hand(P0, &[Card::Rancor])
        .library(P0, &[Card::Forest; 5])
        .actions(&[
            ME.casts(Card::Rancor),
            Resolve,
            ME.activates(Card::Bonesplitter, 1),
            Resolve,
            ME.passes(),
            ME.attacks_with(Card::KoseiPenitentWarlord),
            at(ME, THEM),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            Player(P2).life(15),
            ME.has_cards(Zone::Hand, 5),
        ]),
        Scenario::new("Kosei with a counter and an Aura but no Equipment has no combat trigger")
            .seats(3)
            .interaction(&[Card::Rancor])
            .permanents(
                P0,
                &[Permanent::new(Card::KoseiPenitentWarlord).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::Rancor])
            .library(P0, &[Card::Forest; 5])
            .actions(&[
                ME.casts(Card::Rancor),
                Resolve,
                ME.passes(),
                ME.attacks_with(Card::KoseiPenitentWarlord),
                at(ME, THEM),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                Player(P2).life(20),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
