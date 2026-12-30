// Generated from the card store by `just card header`: notes go below the end marker.
//! Rayami, First of the Fallen {1}{B}{G}{U}
//! Legendary Creature — Vampire, 5/4
//!
//! If a nontoken creature would die, exile that card with a blood counter on it instead.
//! As long as an exiled creature card with a blood counter on it has flying, Rayami has flying. The
//! same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible,
//! lifelink, menace, protection, reach, trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An exiled creature card with a blood counter on it", whoever exiled it and whoever owns it.
const WITH_BLOOD: LentFrom =
    LentFrom::Exile(Filter::All(&[creature(), with_counter(CounterKind::Blood)]));

/// The keywords it names besides protection, which is borrowed with its qualities. An exiled card's
/// "hexproof from [quality]" is had from the same quality.
const NAMED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_FAMILY)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

/// "A nontoken creature" that would die: the replacement is of the move from the battlefield to a
/// graveyard.
const DYING: Filter = Filter::All(&[Filter::InZone(Zone::Battlefield), creature(), nontoken()]);

pub static CARD: CardDef = Printed::RayamiFirstOfTheFallen
    .abilities(&[
        Ability::replacing(&Replacement::put_into_with_counter(
            &DYING,
            Zone::Graveyard,
            Zone::Exile,
            CounterKind::Blood,
        )),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::BorrowKeywords {
                    keywords: NAMED,
                    from: &WITH_BLOOD,
                },
                Modification::BorrowProtection(&WITH_BLOOD),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAYAMI: &str = Card::RayamiFirstOfTheFallen;

    pub const SCENARIOS: &[Scenario] = &[
        // Each nontoken creature that dies with Rayami is exiled with a counter, whoever controls it,
        // and Rayami too.
        Scenario::new("creatures that die together with Rayami are exiled")
            .interaction(&[Card::Damnation])
            .battlefield(
                P0,
                &[
                    RAYAMI,
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[Card::Damnation])
            .actions(&[
                ME.casts(Card::Damnation),
                Resolve,
                ME.has(Zone::Exile, RAYAMI, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.has(Zone::Exile, Prop::Flier, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        // The exiled card has a counter as Rayami's effect put one on it, so Rayami flies over the
        // creature that would block.
        Scenario::new("Rayami flies while an exiled flier has a blood counter")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[RAYAMI, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .hand(P0, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Exile, Prop::Flier, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RAYAMI),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
    ];
}
