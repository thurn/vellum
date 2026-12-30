// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel of Strife {5}{W}{W}
//! Creature — Angel, 6/6
//!
//! Flying
//! As this creature enters, each player chooses war or peace.
//! Creatures controlled by players who chose war get +3/+0.
//! Creatures controlled by players who chose peace get +0/+3.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WAR: Players = Players::WhoChose(0);
const PEACE: Players = Players::WhoChose(1);

pub static CARD: CardDef = Printed::ArchangelOfStrife
    .anchors(&["war", "peace"])
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::WordOfEach)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Whose(&WAR)])),
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Whose(&PEACE)])),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGEL: &str = Card::ArchangelOfStrife;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each player's creatures get the bonus of the word that player chose")
            .battlefield(P0, &[Card::Plains; 7])
            .permanents(P0, &[Permanent::new(Prop::Vanilla)])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[ANGEL])
            .actions(&[
                ME.casts(ANGEL),
                Resolve,
                ME.chooses_anchor("war"),
                THEM.chooses_anchor("peace"),
                ME.pt(ANGEL, 9, 6),
                ME.pt(Prop::Vanilla, 5, 1),
                THEM.pt(Prop::GreenCreature, 2, 5),
            ]),
        Scenario::new("Every player may choose the same word")
            .battlefield(P0, &[Card::Plains; 7])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[ANGEL])
            .actions(&[
                ME.casts(ANGEL),
                Resolve,
                ME.chooses_anchor("peace"),
                THEM.chooses_anchor("peace"),
                ME.pt(ANGEL, 6, 9),
                THEM.pt(Prop::GreenCreature, 2, 5),
            ]),
        Scenario::new("A permanent that becomes a copy of it gives nobody a bonus")
            .interaction(&[Card::MirageMirror])
            .battlefield(P0, &[Card::Plains; 9])
            .permanents(P0, &[Permanent::new(Card::MirageMirror)])
            .hand(P0, &[ANGEL])
            .actions(&[
                ME.casts(ANGEL),
                Resolve,
                ME.chooses_anchor("war"),
                THEM.chooses_anchor("war"),
                ME.activates(Card::MirageMirror, 0),
                ME.targets(ANGEL),
                Resolve,
                ME.controls(ANGEL, 2),
                ME.pt(ANGEL, 9, 6),
            ]),
    ];
}
