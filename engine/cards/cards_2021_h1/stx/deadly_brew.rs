// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Brew {B}{G}
//! Sorcery
//!
//! Each player sacrifices a creature or planeswalker of their choice. If you sacrificed a permanent
//! this way, you may return another permanent card from your graveyard to your hand.
// End of the generated card header.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

const YOUR_PERMANENT_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::PERMANENT),
);

pub static CARD: CardDef = Printed::DeadlyBrew
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), CREATURE_OR_PLANESWALKER, 1),
        if_then(
            Condition::Compare(
                Amount::ThoseOf(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[
                may_choose(
                    you(),
                    Objects::ExceptThose(&YOUR_PERMANENT_CARDS),
                    Prompt::new(Purpose::Look).most(1),
                ),
                return_to_hand(those()),
            ]),
        ),
    ]))])
    .card();
