// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizard's Spellbook {5}{U}{U}
//! Artifact — Book
//!
//! {T}: Exile target instant or sorcery card from a graveyard. Roll a d20. Activate only as a
//! sorcery.
//! 1—9 | Copy that card. You may cast the copy.
//! 10—19 | Copy that card. You may cast the copy by paying {1} rather than paying its mana cost.
//! 20 | Copy each card exiled with this artifact. You may cast any number of the copies without
//! paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOR_ONE: CastTerms = CastTerms {
    instead: Some(mana("{1}")),
    ..CastTerms::PLAIN
};

pub static CARD: CardDef = Printed::WizardsSpellbook
    .abilities(&[Ability::activated(Cost::part(&CostPart::TAP))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ))
        .effect(&sequence(&[
            exile_linked(target()),
            Effect::roll_d(
                20,
                &[
                    row(
                        1,
                        9,
                        &[may_cast_copy_on(
                            you(),
                            Objects::ExiledThisWay,
                            &CastTerms::PLAIN,
                        )],
                    ),
                    row(
                        10,
                        19,
                        &[may_cast_copy_on(you(), Objects::ExiledThisWay, &FOR_ONE)],
                    ),
                    row(
                        20,
                        20,
                        &[may_cast_any_number_of_copies(
                            you(),
                            exiled_with_this(),
                            &CastTerms::FREE,
                        )],
                    ),
                ],
            ),
        ]))
        .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOOK: &str = Card::WizardsSpellbook;

    /// The spell costs {W} and targets a creature, and the Book's controller has blue mana alone.
    const OPENED: Scenario = Scenario::setup()
        .battlefield(P1, &[Prop::Vanilla])
        .graveyard(P1, &[Prop::Sorcery]);

    pub const SCENARIOS: &[Scenario] = &[
        OPENED
            .titled("Wizard's Spellbook has a copy cast for {1} rather than its mana cost")
            .rolls(&[10])
            .battlefield(P0, &[BOOK, Card::Island])
            .actions(&[
                ME.activates(BOOK, 0),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                ME.tapped(Card::Island, 1),
                ME.has(Zone::Exile, Prop::Sorcery, 0),
                THEM.has(Zone::Exile, Prop::Sorcery, 1),
                THEM.life(23),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        OPENED
            .titled("Wizard's Spellbook offers no copy to a player who can't pay {1}")
            .rolls(&[19])
            .battlefield(P0, &[BOOK])
            .actions(&[
                ME.activates(BOOK, 0),
                Resolve,
                stack(0),
                THEM.has(Zone::Exile, Prop::Sorcery, 1),
            ]),
        OPENED
            .titled("Wizard's Spellbook asks for the mana cost of the copy after a low roll")
            .rolls(&[9])
            .battlefield(P0, &[BOOK, Card::Island])
            .actions(&[ME.activates(BOOK, 0), Resolve, stack(0)]),
    ];
}
