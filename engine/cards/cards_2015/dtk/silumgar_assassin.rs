// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar Assassin {1}{B}
//! Creature — Human Assassin, 2/1
//!
//! Creatures with power greater than this creature's power can't block it.
//! Megamorph {2}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, destroy target creature with power 3 or less an opponent
//! controls.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarAssassin
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::GreaterPower)),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    power_at_most(3),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{2}{B}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Silumgar Assassin is blocked by a creature of equal power")
                .battlefield(P0, &[Card::SilumgarAssassin])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::SilumgarAssassin),
                    THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(1, TurnStep::EndOfCombat),
                    ME.has(Zone::Graveyard, Card::SilumgarAssassin, 1),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.life(20),
                ]),
        ];
}
