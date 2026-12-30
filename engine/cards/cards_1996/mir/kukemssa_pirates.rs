// Generated from the card store by `just card header`: notes go below the end marker.
//! Kukemssa Pirates {3}{U}
//! Creature — Human Pirate, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may gain control of target artifact
//! defending player controls. If you do, this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KukemssaPirates
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            may(
                you(),
                &modify(target(), &[Modification::Control], Duration::Indefinite),
            ),
            if_then(
                Condition::Did,
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .card();
