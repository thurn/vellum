// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Mischief {2}{U}
//! Enchantment
//!
//! {3}{U}: Target opponent reveals a card at random from their hand. If it's an instant or sorcery
//! card, exile it. You may cast it without paying its mana cost for as long as it remains exiled.
//! At the beginning of the next end step, if you haven't cast it, return it to its owner's hand.
//! Activate only as a sorcery.
// End of the generated card header.

use crate::prelude::*;

static NEXT_END: Trigger = Trigger::step(TurnStep::End, Players::EachPlayer).next();

pub static CARD: CardDef = Printed::PlaneswalkersMischief
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_at_random(hand_of(&target_player())),
                reveal(those()),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::INSTANT.union(Types::SORCERY))),
                    &sequence(&[
                        exile(those()),
                        permit_cast(you(), those(), Duration::Indefinite, CastTerms::FREE),
                        delay_with(1, those()),
                    ]),
                ),
            ])),
        // A card that was cast is a new object, so only one still in exile returns.
        Ability::triggered(&NEXT_END).effect(&return_to_hand(carried_object())),
    ])
    .card();
