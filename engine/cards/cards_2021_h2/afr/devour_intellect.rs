// Generated from the card store by `just card header`: notes go below the end marker.
//! Devour Intellect {B}
//! Sorcery
//!
//! Target opponent discards a card. If mana from a Treasure was spent to cast this spell, instead
//! that player reveals their hand, you choose a nonland card from it, then that player discards
//! that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevourIntellect
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&if_else(
            Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpentFrom {
                    objects: Objects::This,
                    from: Subtype::Treasure,
                }),
                Comparison::MoreThan,
                Amount::Fixed(0),
            ),
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            &Effect::Discard {
                player: target_player(),
                count: Amount::Fixed(1),
            },
        ))])
    .card();
