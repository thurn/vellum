// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora, the Crashing Wave {2}{G}{U}
//! Legendary Planeswalker — Kiora, loyalty 2
//!
//! +1: Until your next turn, prevent all damage that would be dealt to and dealt by target
//! permanent an opponent controls.
//! −1: Draw a card. You may play an additional land this turn.
//! −5: You get an emblem with "At the beginning of your end step, create a 9/9 blue Kraken creature
//! token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kiora, the Crashing Wave
static KRAKEN: CardDef = Token::KrakenToken.card();
pub static EMBLEM: CardDef =
    card(
        "Kiora, the Crashing Wave Emblem",
        &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&create_tokens(you(), &KRAKEN, 1))])],
    )
    .creating(&[&KRAKEN]);

pub static CARD: CardDef = Printed::KioraTheCrashingWave
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::permanent(Filter::Whose(
                &Players::EachOpponent,
            )))
            .effect(&prevent_all_damage_until_your_next_turn(
                Recipients::Permanents(target()),
                PreventSide::ToAndBy,
            )),
        Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
            draw(you(), 1),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
        Ability::activated(Cost::loyalty(-5)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
