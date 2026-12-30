// Generated from the card store by `just card header`: notes go below the end marker.
//! Mastermind Plum {2}{B}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Whenever Mastermind Plum attacks, exile up to one target card from a graveyard. If an artifact
//! card was exiled this way, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and you
//! lose 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const ARTIFACT_EXILED: Condition = Condition::Compare(
    Amount::Count(&Objects::Matching(
        &Objects::Those,
        Filter::Types(Types::ARTIFACT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MastermindPlum
    .abilities(&[
        whenever_attacks(&sequence(&[
            exile(target()),
            if_then(
                ARTIFACT_EXILED,
                &create_tokens(you(), &TREASURE, 1),
            ),
        ]))
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Any,
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::ManaSpentFrom {
                    objects: Objects::TriggeredOn,
                    from: Subtype::Treasure,
                },
                Comparison::MoreThan,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);
