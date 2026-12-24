// Generated from the card store by `just card header`: notes go below the end marker.
//! Make Your Own Luck {3}{G}{U}
//! Sorcery
//!
//! Look at the top three cards of your library. You may exile a nonland card from among them. If
//! you do, it becomes plotted. Put the rest into your hand. (You may cast it as a sorcery on a
//! later turn without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeYourOwnLuck
    .abilities(&[Ability::spell().effect(&sequence(&[
        look_at(you(), top_of_library(&you(), 3)),
        may_choose(
            you(),
            Objects::Matching(&top_of_library(&you(), 3), nonland()),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Exile, Place::None),
        ),
        // The rest are the top two once one is exiled, and the top three if none was.
        if_else(
            if_you_do(),
            &sequence(&[
                exile(those()),
                permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLOTTED),
                return_to_hand(top_of_library(&you(), 2)),
            ]),
            &return_to_hand(top_of_library(&you(), 3)),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
