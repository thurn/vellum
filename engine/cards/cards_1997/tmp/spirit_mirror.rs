// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Mirror {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if there are no Reflection tokens on the battlefield, create a
//! 2/2 white Reflection creature token.
//! {0}: Destroy target Reflection.
// End of the generated card header.
// Provisional (unread 47ba54c7b454, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static REFLECTION: CardDef = unprinted_token(
    "Reflection Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Reflection]),
    Colors::WHITE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::SpiritMirror
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Reflection),
                    Filter::Token,
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&create_tokens(you(), &REFLECTION, 1)),
        Ability::activated(Cost::mana(ManaCost::NONE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Reflection),
            ))
            .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&REFLECTION]);
