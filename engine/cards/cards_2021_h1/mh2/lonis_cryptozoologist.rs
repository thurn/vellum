// Generated from the card store by `just card header`: notes go below the end marker.
//! Lonis, Cryptozoologist {G}{U}
//! Legendary Creature — Snake Elf Scout, 1/2
//!
//! Whenever another nontoken creature you control enters, investigate.
//! {T}, Sacrifice X Clues: Target opponent reveals the top X cards of their library. You may put a
//! nonland permanent card with mana value X or less from among them onto the battlefield under your
//! control. That player puts the rest on the bottom of their library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

static TARGET_OPPONENT: Players = target_player();

const SACRIFICE_X_CLUES: Cost = Cost::of_parts(&[
    CostPart::TAP,
    CostPart::Chosen(
        CostAction::Sacrifice,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::Subtype(Subtype::Clue),
            other: false,
            measure: Measure::ExactlyX,
        },
    ),
]);

static TAKE_PERMANENT: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::Types(Types::PERMANENT),
        Filter::Not(&Filter::Types(Types::LAND)),
        mana_value_at_most_x(),
    ]),
    to: PutTo::BattlefieldUnderYours { tapped: false },
    different: None,
};

static REVEAL_AND_TAKE: Effect = Effect::Dig {
    player: Players::You,
    library: Some(&TARGET_OPPONENT),
    look: Amount::X,
    take: Taken::ChooseRevealed(&TAKE_PERMANENT),
    top: 0,
    top_optional: false,
    rest: LibraryRest::Bottom(LibraryOrder::Random),
};

pub static CARD: CardDef = Printed::LonisCryptozoologist
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&investigate()),
        Ability::activated(SACRIFICE_X_CLUES)
            .target(&TargetSpec::opponent())
            .effect(&REVEAL_AND_TAKE),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
