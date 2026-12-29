// Generated from the card store by `just card header`: notes go below the end marker.
//! Namor, Atlantean King {1}{W}{U}
//! Legendary Creature — Mutant Merfolk Noble, 2/2
//!
//! Flying
//! Whenever you cast a noncreature spell, create a 1/1 blue Merfolk creature token.
//! Whenever Namor attacks a player who has more life than you, other creatures you control
//! attacking that player get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Namor, Atlantean King
static MERFOLK: CardDef = Token::MerfolkToken.card();

/// "Who has more life than you", comparing the defending player's life total with yours.
const DEFENDER_HAS_MORE_LIFE: Condition = Condition::Compare(
    Amount::Life(Players::DefendingPlayer),
    Comparison::MoreThan,
    Amount::Life(Players::You),
);

/// "Other creatures you control attacking that player."
const OTHER_ATTACKING_THEM: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::AttackingPlayer(&Players::DefendingPlayer),
])));

pub static CARD: CardDef =
    Printed::NamorAtlanteanKing
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &MERFOLK, 1)),
            Trigger::ATTACKS
                .whose(Players::EachOpponent)
                .while_(&DEFENDER_HAS_MORE_LIFE)
                .effect(&modify(
                    OTHER_ATTACKING_THEM,
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                )),
        ])
        .card()
        .creating(&[&MERFOLK]);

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

    const NAMOR: &str = Card::NamorAtlanteanKing;
    const BEAR: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Attacking a player with more life buffs other creatures attacking only that player",
        )
        .seats(3)
        .life(P0, 20)
        .life(P1, 25)
        .life(P2, 20)
        .battlefield(P0, &[NAMOR, BEAR, GIANT])
        .actions(&[
            ME.attacks_with(NAMOR),
            at(ME, THEM),
            ME.attacks_with(BEAR),
            at(ME, THEM),
            ME.attacks_with(GIANT),
            at(ME, Player(P2)),
            stack(1),
            Resolve,
            ME.pt(NAMOR, 2, 2),
            ME.pt(BEAR, 4, 2),
            ME.pt(GIANT, 3, 3),
        ]),
        Scenario::new("Attacking a player with equal life does not trigger")
            .life(P0, 20)
            .life(P1, 20)
            .battlefield(P0, &[NAMOR, BEAR])
            .actions(&[
                ME.attacks_with(NAMOR),
                ME.attacks_with(BEAR),
                stack(0),
                ME.pt(NAMOR, 2, 2),
                ME.pt(BEAR, 2, 2),
            ]),
    ];
}
