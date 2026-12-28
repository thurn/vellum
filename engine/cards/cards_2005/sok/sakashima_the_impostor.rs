// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakashima the Impostor {2}{U}{U}
//! Legendary Creature — Human Rogue, 3/1
//!
//! You may have Sakashima the Impostor enter as a copy of any creature on the battlefield, except
//! its name is Sakashima the Impostor, it's legendary in addition to its other types, and it has
//! "{2}{U}{U}: Return Sakashima the Impostor to its owner's hand at the beginning of the next end
//! step."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SakashimaTheImpostor
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::CREATURE),
            Some(ExceptIx::new(0)),
        )),
        // The delayed ability the granted ability creates (ability 1).
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&delay_with(1, this()))])
    .excepts(&[CopyException(&[
        CopyChange::Name("Sakashima the Impostor"),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();
