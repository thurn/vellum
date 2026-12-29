// Generated from the card store by `just card header`: notes go below the end marker.
//! Phenomenon Investigators {2}{U}{B}
//! Creature — Human Detective, 3/4
//!
//! As this creature enters, choose Believe or Doubt.
//! • Believe — Whenever a nontoken creature you control dies, create a 2/2 black Horror enchantment
//! creature token.
//! • Doubt — At the beginning of your end step, you may return a nonland permanent you own to your
//! hand. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Phenomenon Investigators
static HORROR: CardDef = Token::HorrorToken.card();
const NONTOKEN_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PhenomenonInvestigators
    .anchors(&["Believe", "Doubt"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&NONTOKEN_DIES)
            .effect(&create_tokens(you(), &HORROR, 1))
            .anchored(0),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&sequence(&[
                may_choose(
                    you(),
                    permanents(Filter::All(&[nonland(), Filter::Owned(&Players::You)])),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                return_to_hand(those()),
                if_then(Condition::Did, &draw(you(), 1)),
            ]))
            .anchored(1),
    ])
    .card()
    .creating(&[&HORROR]);
