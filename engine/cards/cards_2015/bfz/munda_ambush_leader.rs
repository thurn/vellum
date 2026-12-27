// Generated from the card store by `just card header`: notes go below the end marker.
//! Munda, Ambush Leader {2}{R}{W}
//! Legendary Creature — Kor Ally, 3/4
//!
//! Haste
//! Rally — Whenever Munda or another Ally you control enters, you may look at the top four cards of
//! your library. If you do, reveal any number of Ally cards from among them, then put those cards
//! on top of your library in any order and the rest on the bottom in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALLY_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Ally), Filter::Whose(&Players::You)]);

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(ALLY_YOU_CONTROL),
);

const CHOOSE_ALLIES: Choose = Choose {
    count: 4,
    up_to: true,
    filter: Filter::Subtype(Subtype::Ally),
    to: PutTo::RevealOnTop,
    different: None,
};

pub static CARD: CardDef = Printed::MundaAmbushLeader
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::May {
        player: Players::You,
        effect: &Effect::Dig {
            player: Players::You,
            library: None,
            look: Amount::Fixed(4),
            take: Taken::Choose(&CHOOSE_ALLIES),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        },
    })])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
