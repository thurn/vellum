// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Sun's Twilight {X}{B}
//! Instant
//!
//! Up to one target creature gets -X/-X until end of turn. If X is 5 or more, return a creature
//! card with mana value X or less from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAPPED_UNDER_YOU: PutOnto = PutOnto {
    objects: Objects::Those,
    under: Some(Players::You),
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::BlackSunsTwilight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
                &sequence(&[
                    choose_cards_among(
                        you(),
                        cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::All(&[creature(), mana_value_at_most_x()]),
                        ),
                        1,
                    ),
                    put_onto_battlefield(&TAPPED_UNDER_YOU),
                ]),
            ),
        ]))])
    .card();
