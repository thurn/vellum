// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigilant Sentry {1}{W}{W}
//! Creature — Human Nomad, 2/2
//!
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has "{T}: Target attacking or blocking creature gets +3/+3 until end of turn."
// End of the generated card header.
// Provisional (unread f0775b2ae20a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigilantSentry
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
