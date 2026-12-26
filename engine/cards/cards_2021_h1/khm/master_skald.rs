// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Skald {4}{W}
//! Creature — Dwarf Warrior, 4/4
//!
//! When this creature enters, you may exile a creature card from your graveyard. If you do, return
//! target artifact or enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterSkald
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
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
            if_then(Condition::Did, &return_to_hand(target())),
        ]))])
    .card();
