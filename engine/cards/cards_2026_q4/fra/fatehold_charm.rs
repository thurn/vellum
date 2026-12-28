// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatehold Charm {W}{U}
//! Instant
//!
//! Choose one —
//! • Draw a card. Empower Jace 2.
//! • Return target spell or creature to its owner's hand.
//! • Creatures you control get +1/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateholdCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[draw(you(), 1), empower_jace(Amount::Fixed(2))]),
            &[],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::SpellOrPermanent,
                Filter::AnyOf(&[Filter::InZone(Zone::Stack), Filter::Types(Types::CREATURE)]),
            )],
        ),
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(1, 2)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
