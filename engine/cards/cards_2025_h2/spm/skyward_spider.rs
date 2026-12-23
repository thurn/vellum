// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyward Spider {W/U}{W/U}
//! Creature — Spider Human Hero, 2/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! This creature has flying as long as it's modified. (Equipment, Auras you control, and counters
//! are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywardSpider
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, Filter::Modified)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
