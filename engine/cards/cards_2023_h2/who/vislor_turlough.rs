// Generated from the card store by `just card header`: notes go below the end marker.
//! Vislor Turlough {3}{B}
//! Legendary Creature — Rogue, 2/5
//!
//! Deal with the Black Guardian — When Vislor Turlough enters, you may have an opponent gain
//! control of it. If you do, it's goaded for as long as they control it.
//! At the beginning of your end step, draw a card, then you lose life equal to the number of cards
//! in your hand.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VislorTurlough
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            may(
                you(),
                &sequence(&[
                    choose_player_among(you(), &Filter::Whose(&Players::EachOpponent)),
                    modify(
                        this(),
                        &[Modification::ControlBy(&Players::Chosen)],
                        Duration::Indefinite,
                    ),
                ]),
            ),
            if_then(
                if_you_do(),
                &Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::GoadedMatching(Objects::This),
                        when: When::AsUsual,
                    },
                    duration: Duration::WhileSameController,
                },
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            draw(you(), 1),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Count(&hand_of(&Players::You)),
            },
        ])),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .wordings(&[Wording::of(1).says_you_at(&[1]).joined(&[Join::Then])])
    .flavor_words(&[FlavorWord::new(0, "Deal with the Black Guardian")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
