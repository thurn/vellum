// Generated from the card store by `just card header`: notes go below the end marker.
//! Smuggler's Surprise {G}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {2} — Mill four cards. You may put up to two creature and/or land cards from among the milled
//!   cards into your hand.
//! + {4}{G} — You may put up to two creature cards from your hand onto the battlefield.
//! + {1} — Creatures you control with power 4 or greater gain hexproof and indestructible until end
//!   of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

const CHOOSE: Effect = may_choose_hidden(
    you(),
    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
    Prompt::new(Purpose::Look)
        .most(2)
        .places(Place::Battlefield, Place::None),
);

const PUT: Effect = put_onto_battlefield(&PutOnto {
    objects: those(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
});

const POWER_FOUR_OR_GREATER: Filter = power_at_least(4);

pub static CARD: CardDef = Printed::SmugglersSurprise
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &sequence(&[
                mill(you(), 4),
                Effect::ChooseCards {
                    player: you(),
                    among: Objects::Matching(
                        &those(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::LAND),
                        ]),
                    ),
                    count: Amount::Fixed(2),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Look).places(Place::Hand, Place::None),
                },
                return_to_hand(those()),
            ]),
            &[],
        )
        .costed(mana("{2}"), None),
        Mode::new(&sequence(&[CHOOSE, PUT]), &[]).costed(mana("{4}{G}"), None),
        Mode::new(
            &modify(
                permanents(Filter::All(&[creature(), yours(), POWER_FOUR_OR_GREATER])),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            &[],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();
