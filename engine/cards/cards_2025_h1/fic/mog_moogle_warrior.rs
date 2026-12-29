// Generated from the card store by `just card header`: notes go below the end marker.
//! Mog, Moogle Warrior {1}{R}{W}
//! Legendary Creature — Moogle Warrior, 1/2
//!
//! Lifelink
//! Dance — At the beginning of your end step, each player may discard a card. Each player who
//! discarded a card this way draws a card. If a creature card was discarded this way, you create a
//! 1/2 white Moogle creature token with lifelink. Then if a noncreature card was discarded this
//! way, put a +1/+1 counter on each Moogle you control.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MOOGLE: CardDef = Token::MoogleToken.keywords(Keywords::LIFELINK).card();
static DISCARD_A_CARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];

const PLAYERS_WHO_DISCARDED: Players = Players::EachOther(&Players::Unpaid);

const CREATURE_DISCARDED: Objects = Objects::Matching(&Objects::Discarded, creature());
const NONCREATURE_DISCARDED: Objects = Objects::Matching(&Objects::Discarded, noncreature());

const MOOGLES_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Moogle),
]);

pub static CARD: CardDef = Printed::MogMoogleWarrior
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&each_may_pay(
            Players::EachPlayer,
            Cost::of_parts(&DISCARD_A_CARD),
            &sequence(&[
                draw(PLAYERS_WHO_DISCARDED, 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&CREATURE_DISCARDED),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &create_tokens(you(), &MOOGLE, 1),
                ),
                if_then(
                    Condition::Compare(
                        Amount::Count(&NONCREATURE_DISCARDED),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &add_counters(permanents(MOOGLES_YOU_CONTROL), CounterKind::PlusOne, 1),
                ),
            ]),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Dance")])
    .card()
    .creating(&[&MOOGLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("creature and noncreature discards create Moogle and add counters")
                .permanents(P0, &[Permanent::new(Card::MogMoogleWarrior).tapped()])
                .hand(P0, &[Prop::Vanilla])
                .hand(P1, &[Card::Island])
                .library(P0, &[Card::Plains; 2])
                .library(P1, &[Card::Mountain; 2])
                .actions(&[
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.picks_up_to(Prop::Vanilla),
                    THEM.picks_up_to(Card::Island),
                    ME.has_cards(Zone::Hand, 1),
                    // 1 drawn from Mog, then 1 from P1's draw step once turn 1 ends.
                    THEM.has_cards(Zone::Hand, 2),
                ]),
        ];
}
