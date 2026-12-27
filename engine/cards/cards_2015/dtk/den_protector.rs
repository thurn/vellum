// Generated from the card store by `just card header`: notes go below the end marker.
//! Den Protector {1}{G}
//! Creature — Human Warrior, 2/1
//!
//! Creatures with power less than this creature's power can't block it.
//! Megamorph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenProtector
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{1}{G}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Den Protector is blocked by a creature of equal power")
                .battlefield(P0, &[Card::DenProtector])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::DenProtector),
                    THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(1, TurnStep::EndOfCombat),
                    ME.has(Zone::Graveyard, Card::DenProtector, 1),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.life(20),
                ]),
        ];
}
