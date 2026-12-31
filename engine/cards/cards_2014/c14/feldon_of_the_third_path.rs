// Generated from the card store by `just card header`: notes go below the end marker.
//! Feldon of the Third Path {1}{R}{R}
//! Legendary Creature — Human Artificer, 2/3
//!
//! {2}{R}, {T}: Create a token that's a copy of target creature card in your graveyard, except it's
//! an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (unread f82b9d3bb707, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeldonOfTheThirdPath
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FELDON: &str = Card::FeldonOfTheThirdPath;
    const LION: &str = Prop::Vanilla;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Feldon's token copy of a creature card in a graveyard can attack at once",
    )
    .battlefield(P0, &[FELDON, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .graveyard(P0, &[LION])
    .actions(&[
        ME.activates(FELDON, 0),
        Resolve,
        ME.controls(LION, 1),
        ME.has(Zone::Graveyard, LION, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(LION),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ])];
}
