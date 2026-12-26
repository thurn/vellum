// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurelia, Exemplar of Justice {2}{R}{W}
//! Legendary Creature — Angel, 2/5
//!
//! Flying
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! At the beginning of combat on your turn, choose up to one target creature you control. Until end
//! of turn, that creature gets +2/+0, gains trample if it's red, and gains vigilance if it's white.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN_GETS: Effect = sequence(&[
    modify(
        target(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ),
    if_then(
        Condition::Is(target(), Filter::Colors(Colors::RED)),
        &modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
    ),
    if_then(
        Condition::Is(target(), Filter::Colors(Colors::WHITE)),
        &modify(
            target(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ),
    ),
]);

pub static CARD: CardDef = Printed::AureliaExemplarOfJustice
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&CHOSEN_GETS),
    ])
    .card();
