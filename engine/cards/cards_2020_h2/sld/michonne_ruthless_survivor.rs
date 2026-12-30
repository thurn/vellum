// Generated from the card store by `just card header`: notes go below the end marker.
//! Michonne, Ruthless Survivor {3}{B}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! When Michonne enters, create two Walker tokens. (They're 2/2 black Zombie creatures.)
//! As long as Michonne is equipped, she must be blocked if able.
//! Whenever Michonne and at least two Zombies attack, she gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WALKER: CardDef = Token::Walker.card();
static ZOMBIE: Filter = Filter::Subtype(Subtype::Zombie);

pub static CARD: CardDef = Printed::MichonneRuthlessSurvivor
    .abilities(&[
        when_enters(&create_tokens(you(), &WALKER, 2)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(Objects::This, Filter::Equipped)),
        Ability::triggered(&Trigger::attacks_with_at_least(
            vellum_card::Subject::This,
            2,
            &ZOMBIE,
            Players::You,
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&WALKER]);
