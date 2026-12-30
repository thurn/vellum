// Generated from the card store by `just card header`: notes go below the end marker.
//! Ken, Burning Brawler {1}{R}{R}
//! Legendary Creature — Human Warrior, 4/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {R/W}: Ken gains first strike until end of turn.
//! Shoryuken — Whenever Ken deals combat damage, you may cast a sorcery spell from your hand with
//! mana value less than or equal to that damage without paying its mana cost.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::KenBurningBrawler
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::mana(mana("{R/W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &const {
                CastTerms::FREE.spells(
                    const {
                        &Filter::All(&[
                            Filter::Types(Types::SORCERY),
                            Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Carried),
                            ),
                        ])
                    },
                )
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AXE: &str = Card::LavaAxe;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ken offers no sorcery with mana value over the damage dealt")
                .interaction(&[AXE])
                .hand(P0, &[AXE])
                .battlefield(P0, &[Card::KenBurningBrawler])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::KenBurningBrawler),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    ME.has(Zone::Hand, AXE, 1),
                ]),
        ];
}
