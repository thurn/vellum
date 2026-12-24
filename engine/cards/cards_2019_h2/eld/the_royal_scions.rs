// Generated from the card store by `just card header`: notes go below the end marker.
//! The Royal Scions {1}{U}{R}
//! Legendary Planeswalker — Will Rowan, loyalty 5
//!
//! +1: Draw a card, then discard a card.
//! +1: Target creature gets +2/+0 and gains first strike and trample until end of turn.
//! −8: Draw four cards. When you do, The Royal Scions deals damage to any target equal to the
//! number of cards in your hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheRoyalScions
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE)),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-8))
            .effect(&sequence(&[draw(you(), 4), reflexive_always(3)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            }),
    ])
    .card();
