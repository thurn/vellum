// Generated from the card store by `just card header`: notes go below the end marker.
//! Arm with Aether {2}{U}
//! Sorcery
//!
//! Until end of turn, creatures you control gain "Whenever this creature deals damage to an
//! opponent, you may return target creature that player controls to its owner's hand."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmWithAether
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
