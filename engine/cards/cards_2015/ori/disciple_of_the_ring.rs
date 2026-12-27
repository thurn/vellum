// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of the Ring {3}{U}{U}
//! Creature — Human Wizard, 3/4
//!
//! {1}, Exile an instant or sorcery card from your graveyard: Choose one —
//! • Counter target noncreature spell unless its controller pays {2}.
//! • This creature gets +1/+1 until end of turn.
//! • Tap target creature.
//! • Untap target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_SPELL: TargetSpec = TargetSpec::one(
    TargetKind::Spell,
    Filter::Not(&Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::DiscipleOfTheRing
    .abilities(&[Ability::activated_modal(
        Cost::of(
            mana("{1}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )],
        ),
        &Modal::choose_one(&[
            Mode::new(
                &unless_its_controller_pays(&counter(target()), mana("{2}")),
                &[NONCREATURE_SPELL],
            ),
            Mode::new(
                &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                &[],
            ),
            Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            Mode::new(&Effect::Untap(target()), &[TargetSpec::creature()]),
        ]),
    )])
    .card();
