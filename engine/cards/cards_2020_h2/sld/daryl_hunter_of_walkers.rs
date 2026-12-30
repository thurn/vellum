// Generated from the card store by `just card header`: notes go below the end marker.
//! Daryl, Hunter of Walkers {2}{R}{G}
//! Legendary Creature — Human Archer, 4/4
//!
//! At the beginning of your upkeep, target opponent creates three Walker tokens. (They're 2/2 black
//! Zombie creatures.)
//! {T}: Daryl deals 2 damage to target creature.
//! Whenever a Zombie an opponent controls dies, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WALKER: CardDef = Token::Walker.card();

const ZOMBIE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::DarylHunterOfWalkers
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(target_player(), &WALKER, 3)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
        Ability::triggered(&ZOMBIE_DIES).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&WALKER]);
