// Generated from the card store by `just card header`: notes go below the end marker.
//! Masked Vandal {1}{G}
//! Creature — Shapeshifter, 1/3
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, you may exile a creature card from your graveyard. If you do, exile
//! target artifact or enchantment an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskedVandal
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ]),
            if_then(Condition::Did, &exile(target())),
        ]))])
    .card();
