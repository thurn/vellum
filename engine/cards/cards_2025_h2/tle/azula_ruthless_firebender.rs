// Generated from the card store by `just card header`: notes go below the end marker.
//! Azula, Ruthless Firebender {2}{B}
//! Legendary Creature — Human Noble, 3/3
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! Whenever Azula attacks, you may discard a card. Then you get an experience counter for each
//! player who discarded a card this turn.
//! {2}{B}: Until end of turn, Azula gets +1/+1 for each experience counter you have and gains
//! menace.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DISCARDED_THIS_TURN: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
    Comparison::MoreThan,
    Amount::Fixed(0),
);

static PLAYERS_WHO_DISCARDED: Amount =
    Amount::PlayersWho(Players::EachPlayer, &DISCARDED_THIS_TURN);

static EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);

pub static CARD: CardDef = Printed::AzulaRuthlessFirebender
    .abilities(&[
        firebending(1),
        whenever_attacks(&sequence(&[
            may(you(), &discard(you(), 1)),
            Effect::AddPlayerCounters {
                player: Players::You,
                kind: CounterKind::Experience,
                count: PLAYERS_WHO_DISCARDED,
            },
        ])),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPtBy {
                    power: &EXPERIENCE,
                    toughness: &EXPERIENCE,
                    signs: PtSigns::Plus,
                },
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
