// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotisserie Elemental {R}
//! Creature — Elemental, 1/1
//!
//! Menace
//! Whenever this creature deals combat damage to a player, put a skewer counter on this creature.
//! Then you may sacrifice it. If you do, exile the top X cards of your library, where X is the
//! number of skewer counters on this creature. You may play those cards this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SKEWERS: Amount = Amount::Counters(Objects::Sacrificed, CounterKind::Skewer);

pub static CARD: CardDef = Printed::RotisserieElemental
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            add_counters(this(), CounterKind::Skewer, 1),
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &sequence(&[
                    exile(top_of_library_amount(&Players::You, &SKEWERS)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELEMENTAL: &str = Card::RotisserieElemental;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The sacrificed Elemental's skewer counters say how many cards to exile")
                .battlefield(P0, &[ELEMENTAL])
                .library(P0, &[ISLAND, ISLAND])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(ELEMENTAL),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.yes(),
                    ME.has_cards(Zone::Exile, 1),
                    ME.has_cards(Zone::Library, 1),
                ]),
        ];
}
