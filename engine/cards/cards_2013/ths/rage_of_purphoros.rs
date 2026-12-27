// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage of Purphoros {4}{R}
//! Sorcery
//!
//! Rage of Purphoros deals 4 damage to target creature. It can't be regenerated this turn. Scry 1.
//! (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageOfPurphoros
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAGE: &str = Card::RageOfPurphoros;
    const POLUKRANOS: &str = Card::PolukranosWorldEater;

    pub const SCENARIOS: &[Scenario] = &[
        // A shield made before Rage resolves is not applied (CR 701.19c).
        Scenario::new("Rage of Purphoros ignores an earlier regeneration shield")
            .hand(P0, &[RAGE, Prop::Regeneration])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Mountain])
            .actions(&[
                ME.casts(Prop::Regeneration),
                Resolve,
                ME.casts(RAGE),
                Resolve,
                ME.done_picking(),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        // Polukranos survives the 4 damage. A shield made afterwards does not save it either.
        Scenario::new("Rage of Purphoros stops a later shield for the rest of the turn")
            .interaction(&[Card::PolukranosWorldEater, Card::HerosDownfall])
            .hand(P0, &[RAGE, Card::HerosDownfall, Prop::Regeneration])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[POLUKRANOS])
            .library(P0, &[Card::Mountain])
            .actions(&[
                ME.casts(RAGE),
                Resolve,
                ME.done_picking(),
                ME.casts(Prop::Regeneration),
                Resolve,
                ME.casts(Card::HerosDownfall),
                Resolve,
                THEM.has(Zone::Graveyard, POLUKRANOS, 1),
            ]),
    ];
}
