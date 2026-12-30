// Generated from the card store by `just card header`: notes go below the end marker.
//! Lara Croft, Tomb Raider {G}{U}{R}
//! Legendary Creature — Human Ranger, 3/4
//!
//! First strike, reach
//! Whenever Lara Croft attacks, exile up to one target legendary artifact card or legendary land
//! card from a graveyard and put a discovery counter on it. You may play a card from exile with a
//! discovery counter on it this turn.
//! Raid — At end of combat on your turn, if you attacked this turn, create a Treasure token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "A card from exile with a discovery counter on it", whoever owns it.
const DISCOVERIES: Objects = Objects::All {
    zone: Zone::Exile,
    filter: with_counter(CounterKind::Discovery),
};

pub static CARD: CardDef = Printed::LaraCroftTombRaider
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Supertypes(Supertypes::LEGENDARY),
                    Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Discovery, 1),
                permit_cast(
                    you(),
                    DISCOVERIES,
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().once(),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Raid")])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LARA: &str = Card::LaraCroftTombRaider;
    const KARAKAS: &str = Card::Karakas;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Lara Croft plays a legendary land from an opponent's graveyard")
                .interaction(&[KARAKAS])
                .battlefield(P0, &[LARA])
                .graveyard(P1, &[KARAKAS])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(LARA),
                    ME.target_count(1),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.plays(KARAKAS),
                    ME.controls(KARAKAS, 1),
                ]),
        ];
}
