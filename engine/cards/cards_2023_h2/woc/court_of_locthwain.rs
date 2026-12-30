// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Locthwain {2}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, exile the top card of target opponent's library. You may play
//! that card for as long as it remains exiled, and mana of any type can be spent to cast it. If
//! you're the monarch, until end of turn, you may cast a spell from among cards exiled with this
//! enchantment without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtOfLocthwain
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile_linked(top_of_library(&target_player(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.played().any_mana(),
                ),
                if_then(
                    Condition::Holds(Players::You, PlayerDesignation::Monarch),
                    &permit_cast(
                        you(),
                        exiled_with_this(),
                        Duration::EndOfTurn,
                        CastTerms::FREE.once(),
                    ),
                ),
            ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
