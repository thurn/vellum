// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghouls' Night Out {3}{B}{B}
//! Sorcery
//!
//! For each player, choose a creature card in that player's graveyard. Put those cards onto the
//! battlefield under your control. They're black Zombies in addition to their other colors and
//! types and they gain decayed. (A creature with decayed can't block. When it attacks, sacrifice it
//! at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static PUT: PutOnto = PutOnto {
    changed: &[
        Modification::AddColors(Colors::BLACK),
        Modification::AddSubtype(Subtype::Zombie),
        Modification::AddKeywords(Keywords::DECAYED),
        Modification::grant(0),
    ],
    ..onto_battlefield_under(those(), you())
};

pub static CARD: CardDef = Printed::GhoulsNightOut
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseCardInEachGraveyard {
                players: Players::EachPlayer,
                among: creature(),
                prompt: Prompt::new(Purpose::Choose).most(1),
            }),
            put_onto_battlefield(&PUT),
        ])),
        Ability::decayed_sacrifice(),
    ])
    // What "they gain decayed" gives each creature.
    .grants(&[Ability::decayed(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
