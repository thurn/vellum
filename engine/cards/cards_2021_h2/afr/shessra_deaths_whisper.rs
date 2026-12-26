// Generated from the card store by `just card header`: notes go below the end marker.
//! Shessra, Death's Whisper {2}{B}{G}
//! Legendary Creature — Human Elf Warlock, 1/3
//!
//! Bewitching Whispers — When Shessra enters, target creature blocks this turn if able.
//! Whispers of the Grave — At the beginning of your end step, if a creature died this turn, you may
//! pay 2 life. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ShessraDeathsWhisper
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
                if_then(if_you_do(), &draw(you(), 1)),
            ])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Bewitching Whispers"),
        FlavorWord::new(1, "Whispers of the Grave"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
