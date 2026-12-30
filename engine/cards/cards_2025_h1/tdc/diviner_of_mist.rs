// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner of Mist {4}{U}
//! Creature — Dragon, 4/5
//!
//! Flying
//! Whenever this creature attacks, mill four cards. You may cast an instant or sorcery spell from
//! your graveyard with mana value 4 or less without paying its mana cost. If that spell would be
//! put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinerOfMist
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        mill(you(), 4),
        may_cast_on(
            you(),
            cards_in(Zone::Graveyard, &Players::You, Filter::Any),
            &const {
                CastTerms::FREE
                    .exiled_instead()
                    .spells(const { &Filter::All(&[instant_or_sorcery(), mana_value_at_most(4)]) })
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIVINER: &str = Card::DivinerOfMist;
    const JAVELIN: &str = Card::FlameJavelin;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Diviner of Mist offers no instant with mana value over 4")
                .interaction(&[JAVELIN])
                .battlefield(P0, &[DIVINER])
                .library(P0, &[JAVELIN, Card::Island, Card::Island, Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(DIVINER),
                    Resolve,
                    ME.has(Zone::Graveyard, JAVELIN, 1),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                ]),
        ];
}
