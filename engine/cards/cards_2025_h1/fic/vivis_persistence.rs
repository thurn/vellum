// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivi's Persistence {1}{R}
//! Instant
//!
//! Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token
//! deals 1 damage to each opponent."
//! Whenever your commander enters or attacks, you may pay {2}. If you do, return this card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOUR_COMMANDER: Filter = Filter::All(&[Filter::Owned(&Players::You), Filter::Commander]);
const ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(YOUR_COMMANDER));
const ENTERS_OR_ATTACKS: Trigger = ENTERS.also(&Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(YOUR_COMMANDER),
));

static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();

pub static CARD: CardDef = Printed::VivisPersistence
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &WIZARD, 1)),
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{2}")),
                if_then(Condition::Did, &return_to_hand(this())),
            ])),
    ])
    .card()
    .creating(&[&WIZARD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
