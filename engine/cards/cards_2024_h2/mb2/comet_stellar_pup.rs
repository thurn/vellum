// Generated from the card store by `just card header`: notes go below the end marker.
//! Comet, Stellar Pup {2}{R}{W}
//! Legendary Planeswalker — Comet, loyalty 5
//!
//! 0: Roll a six-sided die.
//! 1 or 2 — [+2], then create two 1/1 green Squirrel creature tokens. They gain haste until end of
//! turn.
//! 3 — [−1], then return a card with mana value 2 or less from your graveyard to your hand.
//! 4 or 5 — Comet deals damage equal to the number of loyalty counters on him to a creature or
//! player, then [−2].
//! 6 — [+1], and you may activate Comet's loyalty ability two more times this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SQUIRREL: CardDef = Token::SquirrelToken.card();

static TWO_MORE_LOYALTY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraLoyaltyActivations(2),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CometStellarPup
    .abilities(
        &[Ability::activated(Cost::loyalty(0)).effect(&Effect::roll_d(
            6,
            &[
                row(
                    1,
                    2,
                    &[
                        Effect::Keyword(&KeywordEffect::ChangeLoyalty(2)),
                        create_tokens(you(), &SQUIRREL, 2),
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                    ],
                ),
                row(
                    3,
                    3,
                    &[
                        Effect::Keyword(&KeywordEffect::ChangeLoyalty(-1)),
                        choose(
                            you(),
                            cards_in(Zone::Graveyard, &you(), mana_value_at_most(2)),
                            Prompt::new(Purpose::Choose)
                                .most(1)
                                .places(Place::Hand, Place::None),
                        ),
                        return_to_hand(those()),
                    ],
                ),
                row(
                    4,
                    5,
                    &[
                        Effect::Choice(ChoiceEffect::DealDamageToCreatureOrPlayer {
                            amount: Amount::Counters(Objects::This, CounterKind::Loyalty),
                        }),
                        Effect::Keyword(&KeywordEffect::ChangeLoyalty(-2)),
                    ],
                ),
                row(
                    6,
                    6,
                    &[
                        Effect::Keyword(&KeywordEffect::ChangeLoyalty(1)),
                        change_rule(&TWO_MORE_LOYALTY, Duration::EndOfTurn),
                    ],
                ),
            ],
        ))],
    )
    .card()
    .creating(&[&SQUIRREL]);
