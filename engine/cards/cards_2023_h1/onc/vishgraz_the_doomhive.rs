// Generated from the card store by `just card header`: notes go below the end marker.
//! Vishgraz, the Doomhive {2}{W}{B}{G}
//! Legendary Creature — Phyrexian Insect, 3/3
//!
//! Menace, toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When Vishgraz enters, create three 1/1 colorless Phyrexian Mite artifact creature tokens with
//! toxic 1 and "This token can't block."
//! Vishgraz gets +1/+1 for each poison counter your opponents have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

const POISON: Amount = Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison);

pub static CARD: CardDef = Printed::VishgrazTheDoomhive
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::toxic(1),
        when_enters(&create_tokens(you(), &PHYREXIAN_MITE, 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(&POISON, &POISON, PtSigns::Plus)],
        }),
    ])
    .card()
    .creating(&[&PHYREXIAN_MITE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VISHGRAZ: &str = Card::VishgrazTheDoomhive;
    const MITE: &str = Token::PhyrexianMiteToken.name;

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The bonus adds up every opponent's poison counters and not yours")
            .seats(3)
            .battlefield(P0, &[VISHGRAZ])
            .player_counters(P0, &[poison(4)])
            .player_counters(P1, &[poison(2)])
            .player_counters(P2, &[poison(3)])
            .actions(&[ME.pt(VISHGRAZ, 8, 8)]),
        Scenario::new("Opponents without poison counters give no bonus")
            .seats(3)
            .battlefield(P0, &[VISHGRAZ])
            .actions(&[ME.pt(VISHGRAZ, 3, 3)]),
        // Vishgraz and the other creature are offered as blockers, beside declaring no
        // blocks. The three Mites are not.
        Scenario::new("A Phyrexian Mite can't block")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[VISHGRAZ])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(VISHGRAZ),
                Resolve,
                Resolve,
                ME.controls(MITE, 3),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.deciding(DecisionKind::Blocker, 3),
            ]),
    ];
}
