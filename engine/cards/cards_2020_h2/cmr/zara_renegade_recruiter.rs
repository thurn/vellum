// Generated from the card store by `just card header`: notes go below the end marker.
//! Zara, Renegade Recruiter {3}{U}{R}
//! Legendary Creature — Human Pirate, 4/3
//!
//! Flying
//! Whenever Zara attacks, look at defending player's hand. You may put a creature card from it onto
//! the battlefield under your control tapped and attacking that player or a planeswalker they
//! control. Return that creature to its owner's hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::ZaraRenegadeRecruiter
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&sequence(&[
            look_at(you(), hand_of(&defending_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &defending_player(), creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                attacking: Some(Attacking::Players(Defenders::DefendingPlayer)),
                ..onto_battlefield_under(those(), you())
            }),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(Objects::Carried)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
