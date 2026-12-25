// Generated from the card store by `just card header`: notes go below the end marker.
//! Feywild Trickster {2}{U}
//! Creature — Gnome Warlock, 2/2
//!
//! Whenever you roll one or more dice, create a 1/1 blue Faerie Dragon creature token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FAERIE_DRAGON: CardDef = Token::FaerieDragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::FeywildTrickster
        .abilities(&[Ability::triggered(&Trigger::rolled_dice(Players::You))
            .effect(&create_tokens(you(), &FAERIE_DRAGON, 1))])
        .card()
        .creating(&[&FAERIE_DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROLLER: &str = Card::ArcaneInvestigator;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Feywild Trickster makes a Faerie Dragon for each roll")
                .interaction(&[ROLLER])
                .rolls(&[4])
                .battlefield(P0, &[Card::FeywildTrickster, ROLLER])
                .permanents(P0, &[Permanent::new(Card::Island); 6])
                .actions(&[
                    ME.activates(ROLLER, 0),
                    Resolve,
                    Resolve,
                    ME.controls("Faerie Dragon Token", 1),
                ]),
        ];
}
