// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergent Haunting {1}{U}
//! Enchantment
//!
//! At the beginning of your end step, if you haven't cast a spell from your hand this turn and this
//! enchantment isn't a creature, it becomes a 3/3 Spirit creature with flying in addition to its
//! other types.
//! {2}{U}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you haven't cast a spell from your hand this turn".
const NONE_FROM_HAND: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::EmergentHaunting
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::All(&[
                NONE_FROM_HAND,
                Condition::Not(&Condition::Is(Objects::This, creature())),
            ]))
            .effect(&modify(
                this(),
                &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Spirit),
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&surveil(you(), 1)),
    ])
    .card();
