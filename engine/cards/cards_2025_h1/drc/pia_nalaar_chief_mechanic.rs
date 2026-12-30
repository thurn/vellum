// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia Nalaar, Chief Mechanic {G}{U}{R}
//! Legendary Creature — Human Artificer, 2/4
//!
//! Whenever one or more artifact creatures you control deal combat damage to a player, you get
//! {E}{E} (two energy counters).
//! At the beginning of your end step, you may pay one or more {E}. If you do, create an X/X
//! colorless Vehicle artifact token named Nalaar Aetherjet with flying and crew 2, where X is the
//! amount of {E} paid this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pia Nalaar, Chief Mechanic
use vellum_card::SizedTokens;
static NALAAR_AETHERJET: CardDef = Token::NalaarAetherjet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::crew(2), Ability::sized_by_x()])
    .card();
static SIZED_AETHERJET: SizedTokens = SizedTokens {
    player: you(),
    token: &NALAAR_AETHERJET,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::CountersPaid),
};
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::PiaNalaarChiefMechanic
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_positive_counters(you(), CounterKind::Energy),
            if_then(if_you_do(), &Effect::CreateSizedTokens(&SIZED_AETHERJET)),
        ])),
    ])
    .card()
    .creating(&[&NALAAR_AETHERJET]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
