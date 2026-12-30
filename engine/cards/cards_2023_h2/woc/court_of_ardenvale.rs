// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Ardenvale {2}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, return target permanent card with mana value 3 or less from
//! your graveyard to your hand. If you're the monarch, return that permanent card to the
//! battlefield instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtOfArdenvale
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&if_else(
                Condition::Holds(Players::You, PlayerDesignation::Monarch),
                &return_to_battlefield(target()),
                &return_to_hand(target()),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
