// Generated from the card store by `just card header`: notes go below the end marker.
//! War's Toll {3}{R}
//! Enchantment
//!
//! Whenever an opponent taps a land for mana, tap all lands that player controls.
//! If a creature an opponent controls attacks, all creatures that opponent controls attack if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever an opponent taps a land for mana".
static OPPONENT_TAPS: Trigger =
    Trigger::tapped_for_mana(vellum_card::Subject::A(land()), Players::EachOpponent);

/// "If a creature an opponent controls attacks, all creatures that opponent controls attack if
/// able."
static ALL_OR_NONE: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::AllAttackIfAnyDoes,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WarsToll
    .abilities(&[
        Ability::triggered(&OPPONENT_TAPS).effect(&Effect::Tap(permanents_controlled_by(
            &Players::ThatPlayer,
            land(),
        ))),
        Ability::rule_change(&ALL_OR_NONE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOLL: &str = Card::WarsToll;

    const fn two_attackers(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[TOLL])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        two_attackers("one attacker makes the rest attack through War's Toll").actions(&[
            THEM.attacks_with(Prop::Flier),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.tapped(Prop::Flier, 1),
            THEM.tapped(Prop::Vanilla, 1),
        ]),
        two_attackers("War's Toll lets every creature stay home").actions(&[
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.tapped(Prop::Vanilla, 0),
        ]),
        // Listing the second attacker reads a copy of the board with the first taken out of
        // combat, where Orcish Oriflamme's bonus has to be worked out again.
        two_attackers("War's Toll lists the next attacker beside an attacking-creature bonus")
            .interaction(&[Card::OrcishOriflamme])
            // This names the whole of the attacker's board again, with the bonus on it.
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier, Card::OrcishOriflamme])
            .actions(&[
                THEM.attacks_with(Prop::Flier),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.tapped(Prop::Flier, 1),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("War's Toll taps every land of an opponent who taps one for mana")
            .battlefield(P0, &[TOLL])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P1, &[Prop::GreenCreature])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Prop::GreenCreature),
                Resolve,
                THEM.tapped(Card::Forest, 3),
            ]),
    ];
}
