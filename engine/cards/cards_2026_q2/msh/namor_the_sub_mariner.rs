// Generated from the card store by `just card header`: notes go below the end marker.
//! Namor the Sub-Mariner {1}{U}{U}
//! Legendary Creature — Mutant Merfolk Villain, */4
//!
//! Flying
//! Namor's power is equal to the number of Merfolk you control.
//! Whenever you cast a noncreature spell with one or more blue mana symbols in its mana cost,
//! create that many 1/1 blue Merfolk creature tokens.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MERFOLK: CardDef = Token::MerfolkToken.card();

/// "That many": the blue mana symbols of the spell the ability triggered on.
const BLUE_SYMBOLS: Amount = Amount::ManaSymbols {
    objects: Objects::TriggeredOn,
    colors: Colors::BLUE,
};

pub static CARD: CardDef = Printed::NamorTheSubMariner
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[noncreature(), Filter::with_mana_symbol(Colors::BLUE)]),
        ))
        .effect(&create_tokens_arriving(
            you(),
            &MERFOLK,
            BLUE_SYMBOLS,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&MERFOLK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NAMOR: &str = Card::NamorTheSubMariner;
    /// Enough to cast the sorcery and still be able to answer, so that each player is asked.
    const ISLANDS: &[&str] = &[
        NAMOR,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Counterspell costs {U}{U}. It has left the stack when Namor's ability resolves, which
        // reads the mana cost the spell had there.
        Scenario::new("Namor counts the blue symbols of a spell that was countered")
            .battlefield(P0, ISLANDS)
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Prop::UntargetedSpell, Prop::Instant])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(Prop::UntargetedSpell),
                stack(2),
                ME.passes(),
                THEM.casts(Prop::Instant),
                stack(3),
                Resolve,
                stack(1),
                ME.has(Zone::Graveyard, Prop::UntargetedSpell, 1),
                Resolve,
                ME.controls(Token::MerfolkToken.name, 1),
                ME.pt(NAMOR, 2, 4),
            ]),
    ];
}
