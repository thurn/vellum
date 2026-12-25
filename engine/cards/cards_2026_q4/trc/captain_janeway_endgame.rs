// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Janeway, Endgame {1}{U}{R}{W}
//! Legendary Creature — Human Officer, 3/3
//!
//! Whenever one or more Officers you control deal combat damage to a player, you draw a card and
//! create a 1/1 red Officer creature token.
//! {2}, Tap an untapped creature you control: Captain Janeway can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 88747c3b524c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Captain Janeway, Endgame
use vellum_card::cost::{Chosen, Measure};
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Subtype(Subtype::Officer),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::CaptainJanewayEndgame
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            draw(you(), 1),
            create_tokens(you(), &OFFICER, 1),
        ])),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            )],
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).says_you_at(&[0]).joined(&[Join::And])])
    .card()
    .creating(&[&OFFICER]);
