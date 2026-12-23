// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthen Ally {G}
//! Creature — Human Soldier Ally, 0/2
//!
//! This creature gets +1/+0 for each color among Allies you control.
//! {2}{W}{U}{B}{R}{G}: Earthbend 5. (Target land you control becomes a 0/0 creature with haste
//! that's still a land. Put five +1/+1 counters on it. When it dies or is exiled, return it to the
//! battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthenAlly
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Distinct(
                    Quality::Color,
                    &permanents(Filter::All(&[Filter::Subtype(Subtype::Ally), yours()])),
                ),
                &Amount::Fixed(0),
            )],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}{U}{B}{R}{G}")))
            .target(&earthbend_target())
            .effect(&earthbend(target(), Amount::Fixed(5))),
    ])
    .card();
