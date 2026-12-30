// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Vanguard {2}{W}
//! Creature — Human Rebel, 2/2
//!
//! When this creature blocks, at end of combat, destroy it and all creatures it blocked this turn.
//! {5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantVanguard
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::And(
                &this(),
                &Objects::BlockedEarlierBy(&this()),
            ))),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(4)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VANGUARD: &str = Card::DefiantVanguard;
    const BOLT: &str = Card::LightningBolt;
    const FLIER: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("what it blocked is destroyed though the Vanguard died first")
                .interaction(&[BOLT])
                .at(2, P1, TurnStep::BeginningOfCombat)
                .hand(P0, &[BOLT])
                .battlefield(P0, &[VANGUARD, Card::Mountain])
                .battlefield(P1, &[FLIER])
                .actions(&[
                    ME.passes(),
                    THEM.attacks_with(FLIER),
                    ME.passes(),
                    ME.chooses(DecisionKind::Blocker, VANGUARD),
                    ME.casts(BOLT),
                    ME.targets(VANGUARD),
                    Resolve,
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.has(Zone::Graveyard, FLIER, 1),
                ]),
        ];
}
