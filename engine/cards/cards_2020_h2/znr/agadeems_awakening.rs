// Generated from the card store by `just card header`: notes go below the end marker.
//! Agadeem's Awakening {X}{B}{B}{B}
//! Sorcery
//!
//! Return from your graveyard to the battlefield any number of target creature cards that each have
//! a different mana value X or less.
//!
//! Agadeem, the Undercrypt
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AgadeemsAwakening,
    PrintedShape::AgadeemsAwakening,
    &[
        Printed::AgadeemsAwakening.abilities(&[Ability::spell()
            .target(
                &TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        mana_value_at_most_x(),
                    ]),
                )
                .different(Quality::ManaValue),
            )
            .effect(&return_to_battlefield(target()))]),
        Printed::AgadeemTheUndercrypt.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::AgadeemsAwakening;
    const ZERO: &str = Card::Ornithopter;
    const ONE: &str = Card::SavannahLions;
    const TWO: &str = Card::GrizzlyBears;
    const FOUR: &str = Card::HillGiant;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, &[Card::Swamp; 5])
        .graveyard(P0, &[ZERO, ONE, TWO, TWO, FOUR]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("returns one card of each mana value up to X")
            .actions(&[
                ME.casts(SPELL),
                ME.x(2),
                ME.target_count(3),
                ME.targets(TWO),
                // The other Bears have the same mana value, and the Giant's is above X.
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(ONE),
                Resolve,
                ME.controls(ZERO, 1),
                ME.controls(ONE, 1),
                ME.controls(TWO, 1),
                ME.has(Zone::Graveyard, TWO, 1),
                ME.has(Zone::Graveyard, FOUR, 1),
            ]),
        BASE.titled("with X zero it returns a card with mana value zero")
            .actions(&[
                ME.casts(SPELL),
                ME.x(0),
                ME.target_count(1),
                Resolve,
                ME.controls(ZERO, 1),
                ME.has(Zone::Graveyard, ONE, 1),
            ]),
        BASE.titled("a card that left the graveyard does not stop the others")
            .interaction(&[Card::Cremate])
            .hand(P1, &[Card::Cremate])
            .battlefield(P1, &[Card::Swamp])
            .library(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(SPELL),
                ME.x(2),
                ME.target_count(2),
                ME.targets(TWO),
                ME.targets(ONE),
                THEM.casts(Card::Cremate),
                THEM.targets(ONE),
                Resolve,
                ME.controls(TWO, 1),
                ME.controls(ONE, 0),
            ]),
    ];
}
