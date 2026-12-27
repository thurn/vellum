// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Scuttler {8}
//! Creature — Eldrazi Crab, 4/5
//!
//! Emerge {6}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, you may return target instant or sorcery card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingScuttler
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .casting(&[CastingOption::emerge(
        mana("{6}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
