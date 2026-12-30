// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetzin, Gnome Champion {U}{R}{W}
//! Legendary Artifact Creature — Gnome, 2/2
//!
//! Whenever Tetzin or another double-faced artifact you control enters, mill three cards. You may
//! put an artifact card from among them into your hand.
//! Craft with six artifacts {4} ({4}, Exile this artifact, Exile the six from among other
//! permanents you control and/or cards from your graveyard: Return this card transformed under its
//! owner's control. Craft only as a sorcery.)
//!
//! The Golden-Gear Colossus
//! Legendary Artifact Creature — Gnome, 6/6
//!
//! Vigilance, trample
//! Whenever The Golden-Gear Colossus enters or attacks, transform up to one other target
//! double-faced artifact you control. Create two 1/1 colorless Gnome artifact creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static GNOME: CardDef = Token::GnomeToken.card();

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);

static THIS_OR_DOUBLE_FACED_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        Filter::DoubleFaced,
        ARTIFACT,
        Filter::Whose(&Players::You),
    ])),
);

/// "Up to one other target double-faced artifact you control".
static OTHER_DOUBLE_FACED: TargetSpec = TargetSpec::up_to_one(
    TargetKind::Permanent,
    Filter::All(&[Filter::DoubleFaced, ARTIFACT, Filter::Whose(&Players::You)]),
)
.other();

static TRANSFORM_AND_CREATE: Effect =
    sequence(&[transform(target()), create_tokens(you(), &GNOME, 2)]);

pub static CARD: CardDef = card_with_shape(
    Card::TetzinGnomeChampion,
    PrintedShape::TetzinGnomeChampion,
    &[
        Printed::TetzinGnomeChampion.abilities(&[
            Ability::triggered(&THIS_OR_DOUBLE_FACED_ENTERS).effect(&sequence(&[
                mill(you(), 3),
                may_choose(
                    you(),
                    matching(&those(), ARTIFACT),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ])),
            Ability::craft(Cost::of(
                mana("{4}"),
                &CostPart::craft(Chosen::materials(ARTIFACT, Measure::Count(6))),
            )),
        ]),
        Printed::TheGoldenGearColossus
            .keywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&OTHER_DOUBLE_FACED)
                    .effect(&TRANSFORM_AND_CREATE),
                Ability::triggered(&Trigger::ATTACKS)
                    .target(&OTHER_DOUBLE_FACED)
                    .effect(&TRANSFORM_AND_CREATE)
                    .in_paragraph_before(),
            ]),
    ],
)
.creating(&[&GNOME]);
