// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra, Claimed by Gix {2}{B}{R}
//! Legendary Creature — Phyrexian Human Artificer, 3/5
//!
//! Whenever you attack, each opponent loses X life and you gain X life, where X is the number of
//! attacking creatures. If Mishra, Claimed by Gix and a creature named Phyrexian Dragon Engine are
//! attacking, and you both own and control them, exile them, then meld them into Mishra, Lost to
//! Phyrexia. It enters tapped and attacking.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING_CREATURE: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]);

/// "X is the number of attacking creatures".
const ATTACKERS: Amount = Amount::Count(&permanents(ATTACKING_CREATURE));

pub static CARD: CardDef = card_with_shape(
    Card::MishraClaimedByGix,
    PrintedShape::MishraClaimedByGix,
    &[Printed::MishraClaimedByGix
        .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: ATTACKERS,
                },
                Effect::GainLife {
                    player: you(),
                    amount: ATTACKERS,
                },
                if_then(
                    Condition::All(&[
                        Condition::Is(Objects::This, Filter::Attacking),
                        own_and_control_meld_pair(ATTACKING_CREATURE),
                    ]),
                    &meld_attacking(ATTACKING_CREATURE),
                ),
            ]))])
        .wordings(&[Wording::of(0).joined(&[Join::And])])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISHRA: &str = Card::MishraClaimedByGix;
    const ENGINE: &str = Card::PhyrexianDragonEngine;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("Mishra, Claimed by Gix: melds with the Dragon Engine and enters attacking")
            .interaction(&[ENGINE, Card::MishraLostToPhyrexia])
            .battlefield(P0, &[MISHRA, ENGINE])
            .actions(&[
                ME.attacks_with(MISHRA),
                ME.attacks_with(ENGINE),
                Resolve,
                ME.life(22),
                THEM.life(18),
                ME.attacking(Card::MishraLostToPhyrexia, 1),
                ME.tapped(Card::MishraLostToPhyrexia, 1),
            ]),
        Scenario::setup()
            .titled("Mishra, Claimed by Gix: the melded Mishra may attack a planeswalker")
            .interaction(&[ENGINE, Card::MishraLostToPhyrexia])
            .battlefield(P0, &[MISHRA, ENGINE])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.attacks_with(MISHRA),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.attacks_with(ENGINE),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                Resolve,
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.attacking(Card::MishraLostToPhyrexia, 1),
            ]),
    ];
}
