// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydro-Man, Fluid Felon {U}{U}
//! Legendary Creature — Elemental Villain, 2/2
//!
//! Whenever you cast a blue spell, if Hydro-Man is a creature, he gets +1/+1 until end of turn.
//! At the beginning of your end step, untap Hydro-Man. Until your next turn, he becomes a land and
//! gains "{T}: Add {U}." (He's not a creature during that time.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HydroManFluidFelon
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .only_if(&Condition::Is(Objects::This, creature()))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Untap(this()),
            modify(
                this(),
                &[Modification::SetTypes(Types::LAND), Modification::grant(0)],
                Duration::UntilYourNextTurn,
            ),
        ])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();
