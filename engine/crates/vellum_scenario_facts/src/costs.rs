//! The facts of a cost: its mana and each of its parts, as the oracle exporters read them.

use serde::Serialize;
use vellum_card::{Cost, CostAction, CostPart, Measure, Removed};

use super::parts::mana_text;
use super::variant;

/// A cost: its mana in Scryfall's notation, then its other parts in the order printed.
#[derive(Debug, Serialize)]
pub struct CostFacts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartFacts>,
}

/// One part of a cost that is not mana.
#[allow(clippy::struct_excessive_bools, reason = "each is a fact of its own")]
#[derive(Debug, Default, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one measure of a cost that has no number"
)]
pub struct PartFacts {
    /// Tap, Sacrifice, Discard, Exile, Reveal or `RemoveCounter`; Loyalty, Life or `OneOf`.
    pub action: String,
    /// Done to the object the cost is on (`This`) or to objects its payer chooses (`Chosen`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter: Option<String>,
    /// Where chosen objects are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub other: bool,
    /// How many chosen objects pay it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u8>,
    /// Chosen objects of at least this total power, as crew's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_power: Option<u8>,
    /// For "any number of cards with N or more card types among them", N.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_types: Option<u8>,
    /// For "any number of cards with total mana value N or greater", collecting evidence's, N.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_mana_value: Option<u8>,
    /// Only some cards count toward `total_mana_value`, so it isn't "collect evidence" (see
    /// CR 701.59a), which exiles any: "any number of historic cards".
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub filtered: bool,
    /// For evidence of the total mana value of the permanents the spell targets.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub targets_mana_value: bool,
    /// Chosen objects tapped each for one generic mana, up to this many, as waterbend's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub for_generic: Option<u8>,
    /// Chosen objects tapped each for one generic mana, up to the X announced, as "Waterbend
    /// {X}" has it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub for_generic_x: bool,
    /// "Tap X untapped artifacts you control": as many as the announced X.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub exactly_x: bool,
    /// "Sacrifice half the lands you control, rounded up": half of those there are.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub half_up: bool,
    /// "Exile one or more other artifacts you control with total mana value X": chosen objects
    /// whose mana values come to the announced X.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub total_mana_value_x: bool,
    /// Chosen objects, this many or more, as Radiant Lotus's "Sacrifice one or more artifacts".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_least: Option<u8>,
    /// Chosen objects, exactly this many and no two with the same name, as Transmutation Font's
    /// "Sacrifice three artifact tokens with different names".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub different_names: Option<u8>,
    /// Chosen objects, any number up to this many, none included, as harmonize's tap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up_to: Option<u8>,
    /// Loyalty counters put on (positive) or removed, or life paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i16>,
    /// Counters removed whose number the card leaves open: "X", "any number of" or "all".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counted: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub one_of: Vec<CostFacts>,
}

pub(super) fn cost_facts(cost: &Cost) -> Option<CostFacts> {
    // As Oracle text writes an ability's cost, a two-color one in its pair's order ("{3}{G}{W}").
    let mana = (!cost.mana.is_zero()).then(|| vellum_card_text::mana_text(cost.mana));
    let parts: Vec<PartFacts> = cost.parts().iter().map(part_facts).collect();
    (mana.is_some() || !parts.is_empty()).then_some(CostFacts { mana, parts })
}

/// The cost of `ability`, whose number of counters to remove is "one or more" where it can't be 0.
pub(super) fn of_ability(ability: &vellum_card::Ability) -> Option<CostFacts> {
    let mut facts = cost_facts(ability.cost())?;
    if ability.least_x() > 0 {
        for part in &mut facts.parts {
            if part.counted == counted(Removed::AnyNumber) {
                part.counted = Some("one or more");
            }
        }
    }
    Some(facts)
}

/// The words for a number of counters that the card does not print.
fn counted(removed: Removed) -> Option<&'static str> {
    match removed {
        Removed::Exactly(_) => None,
        Removed::X => Some("X"),
        Removed::AnyNumber => Some("any number of"),
        Removed::All => Some("all"),
        Removed::For(_) => Some("that many"),
    }
}

pub(super) fn part_facts(part: &CostPart) -> PartFacts {
    let action = |done: CostAction| match done {
        // A counter of any kind has no `counter`.
        CostAction::RemoveCounter(kind) => ("RemoveCounter".to_owned(), kind.map(|k| variant(&k))),
        // Blight's: the kind here, and how many in `amount`.
        CostAction::PutCounters(kind, _) => ("PutCounters".to_owned(), Some(variant(&kind))),
        // Blight X's, whose number is the X announced.
        CostAction::PutXCounters(kind) => ("PutXCounters".to_owned(), Some(variant(&kind))),
        _ => (variant(&done), None),
    };
    match *part {
        // "Remove two +1/+1 counters from this creature": the kind and how many.
        CostPart::This(CostAction::RemoveCounters(kind, removed)) => PartFacts {
            action: "RemoveCounters".to_owned(),
            of: Some("This"),
            counter: kind.map(|k| variant(&k)),
            count: if let Removed::Exactly(n) = removed {
                Some(n)
            } else {
                None
            },
            counted: counted(removed),
            ..PartFacts::default()
        },
        CostPart::This(done) => {
            let (action, counter) = action(done);
            PartFacts {
                action,
                of: Some("This"),
                counter,
                amount: if let CostAction::PutCounters(_, n) = done {
                    Some(i16::from(n))
                } else {
                    None
                },
                ..PartFacts::default()
            }
        }
        CostPart::Chosen(..) | CostPart::Materials(_) => {
            let (done, chosen, of) = match *part {
                CostPart::Chosen(done, chosen) => (done, chosen, "Chosen"),
                CostPart::Materials(chosen) => (CostAction::Exile, chosen, "Materials"),
                _ => unreachable!("matched above"),
            };
            let (action, counter) = action(done);
            let mut out = PartFacts {
                action,
                of: Some(of),
                counter,
                zone: Some(variant(&chosen.zone)),
                other: chosen.other,
                ..PartFacts::default()
            };
            if let CostAction::PutCounters(_, n) = done {
                out.amount = Some(i16::from(n));
            }
            match chosen.measure {
                Measure::Count(n)
                | Measure::SameName(n)
                | Measure::SharedColor(n)
                | Measure::SharedCardType(n)
                | Measure::SharedCreatureType(n) => {
                    out.count = Some(n);
                }
                Measure::EachOf(kinds) => out.count = u8::try_from(kinds.len()).ok(),
                Measure::AtLeast(n) => out.at_least = Some(n),
                Measure::DifferentNames(n) => out.different_names = Some(n),
                Measure::TotalPower(n) => out.total_power = Some(n),
                Measure::CardTypes(n) => out.card_types = Some(n),
                Measure::TotalManaValue(n) => {
                    out.total_mana_value = Some(n);
                    out.filtered = chosen.filter != vellum_card::Filter::Any;
                }
                Measure::TargetsManaValue => out.targets_mana_value = true,
                Measure::ForGeneric(n) => out.for_generic = Some(n),
                Measure::UpTo(n) => out.up_to = Some(n),
                Measure::ForGenericX => out.for_generic_x = true,
                // No printed cost has ForMana: convoke's part is the rules', not a face's.
                // "Sacrifice all creatures you control": nothing is chosen.
                // The generated scenarios stock no graveyard for mana symbols: the card's own do.
                // How many a counted exile takes depends on the game, which the card's own
                // scenarios set up.
                Measure::ForMana
                | Measure::All
                | Measure::ManaSymbols(..)
                | Measure::CountOf(_) => {}
                Measure::ExactlyX => out.exactly_x = true,
                Measure::HalfUp => out.half_up = true,
                Measure::TotalManaValueX => out.total_mana_value_x = true,
            }
            out
        }
        // "Choose a creature you control or a warped creature card you own in exile".
        CostPart::Choose(_) => PartFacts {
            action: "Choose".to_owned(),
            of: Some("Choose"),
            count: Some(1),
            ..PartFacts::default()
        },
        CostPart::Loyalty(n) => PartFacts {
            action: "Loyalty".to_owned(),
            amount: Some(i16::from(n)),
            ..PartFacts::default()
        },
        CostPart::LoyaltyX => PartFacts {
            action: "Loyalty".to_owned(),
            counted: counted(Removed::X),
            ..PartFacts::default()
        },
        CostPart::Life(n) => PartFacts {
            action: "Life".to_owned(),
            amount: Some(i16::from(n)),
            ..PartFacts::default()
        },
        CostPart::OpponentGainsLife(n) => PartFacts {
            action: "OpponentGainsLife".to_owned(),
            amount: Some(i16::from(n)),
            ..PartFacts::default()
        },
        CostPart::EachOtherPlayerGainsLife(n) => PartFacts {
            action: "EachOtherPlayerGainsLife".to_owned(),
            amount: Some(i16::from(n)),
            ..PartFacts::default()
        },
        CostPart::TargetOpponentDraws(n) => PartFacts {
            action: "TargetOpponentDraws".to_owned(),
            amount: Some(i16::from(n)),
            ..PartFacts::default()
        },
        CostPart::LifeX => PartFacts {
            action: "LifeX".to_owned(),
            ..PartFacts::default()
        },
        // Life, generic mana or counters for an amount, whose value the instruction's own words say.
        CostPart::LifeFor(_) => PartFacts {
            action: "LifeFor".to_owned(),
            ..PartFacts::default()
        },
        CostPart::ManaForOthersInGraveyard(_) => PartFacts {
            action: "ManaForOthersInGraveyard".to_owned(),
            ..PartFacts::default()
        },
        CostPart::ManaForEach(..) => PartFacts {
            action: "ManaForEach".to_owned(),
            ..PartFacts::default()
        },
        CostPart::GenericFor(_) => PartFacts {
            action: "GenericFor".to_owned(),
            ..PartFacts::default()
        },
        CostPart::PayCounters(kind, n) => PartFacts {
            action: "PayCounters".to_owned(),
            counter: Some(variant(&kind)),
            count: Some(n),
            ..PartFacts::default()
        },
        CostPart::PayCountersFor(kind, _) => PartFacts {
            action: "PayCountersFor".to_owned(),
            counter: Some(variant(&kind)),
            ..PartFacts::default()
        },
        // The oracles apply their own restriction to the mana the scenario supplies.
        CostPart::SpendOnlyOnX(_) | CostPart::SpendOnlyOnXColors(_) => PartFacts {
            action: "SpendOnlyOnX".to_owned(),
            ..PartFacts::default()
        },
        CostPart::PayCountersX(kind) => PartFacts {
            action: "PayCountersX".to_owned(),
            counter: Some(variant(&kind)),
            ..PartFacts::default()
        },
        // "Mill N cards": how many.
        CostPart::Mill(n) => PartFacts {
            action: "Mill".to_owned(),
            count: Some(n),
            ..PartFacts::default()
        },
        CostPart::ExileTop(n) => PartFacts {
            action: "ExileTop".to_owned(),
            count: Some(n),
            ..PartFacts::default()
        },
        // Nobody chooses them, so an oracle is told no card.
        CostPart::ExileTopOfGraveyard { count, .. } => PartFacts {
            action: "ExileTopOfGraveyard".to_owned(),
            count: Some(count),
            ..PartFacts::default()
        },
        CostPart::DiscardAtRandom(n) => PartFacts {
            action: "DiscardAtRandom".to_owned(),
            count: Some(n),
            ..PartFacts::default()
        },
        CostPart::DiscardAtRandomX => PartFacts {
            action: "DiscardAtRandomX".to_owned(),
            ..PartFacts::default()
        },
        CostPart::RollDie(sides) => PartFacts {
            action: "RollDie".to_owned(),
            count: Some(sides),
            ..PartFacts::default()
        },
        // Its mana is the card's own mana cost, which the oracles work out themselves.
        CostPart::ItsManaCost => PartFacts {
            action: "ItsManaCost".to_owned(),
            ..PartFacts::default()
        },
        CostPart::ManaCostOf(_) => PartFacts {
            action: "ManaCostOf".to_owned(),
            ..PartFacts::default()
        },
        CostPart::PaidCardManaCost => PartFacts {
            action: "PaidCardManaCost".to_owned(),
            ..PartFacts::default()
        },
        // The oracles work out the amount themselves too.
        CostPart::GenericMana(_) => PartFacts {
            action: "GenericMana".to_owned(),
            ..PartFacts::default()
        },
        CostPart::Granter(done) => PartFacts {
            action: action(done).0,
            of: Some("Granter"),
            ..PartFacts::default()
        },
        CostPart::UnattachFromSource(_) => PartFacts {
            action: "Unattach".to_owned(),
            of: Some("Source"),
            ..PartFacts::default()
        },
        // "Behold a Dragon": one card in hand or permanent, which the scenario's pick names.
        CostPart::Behold(_) => PartFacts {
            action: "Behold".to_owned(),
            ..PartFacts::default()
        },
        CostPart::BeholdAndExile(_) => PartFacts {
            action: "BeholdAndExile".to_owned(),
            ..PartFacts::default()
        },
        // "Choose a creature type", which the scenario's answer names.
        CostPart::BeholdMany { count: 0, .. } => PartFacts {
            action: "ChooseType".to_owned(),
            ..PartFacts::default()
        },
        // "Behold three Elementals", or "two creatures of that type", whose type the scenario's
        // answer names first.
        CostPart::BeholdMany {
            count, choose_type, ..
        } => PartFacts {
            action: if choose_type {
                "BeholdManyOfType".to_owned()
            } else {
                "BeholdMany".to_owned()
            },
            count: Some(count),
            ..PartFacts::default()
        },
        CostPart::RevealHand => PartFacts {
            action: "RevealHand".to_owned(),
            ..PartFacts::default()
        },
        CostPart::GetPoison(n) => PartFacts {
            action: "GetPoison".to_owned(),
            count: Some(n),
            ..PartFacts::default()
        },
        CostPart::StickerKicker => PartFacts {
            action: "StickerKicker".to_owned(),
            ..PartFacts::default()
        },
        CostPart::DiscardHand => PartFacts {
            action: "DiscardHand".to_owned(),
            ..PartFacts::default()
        },
        CostPart::OneOf(costs) => PartFacts {
            action: "OneOf".to_owned(),
            one_of: costs
                .iter()
                .map(|cost| {
                    cost_facts(cost).unwrap_or(CostFacts {
                        mana: None,
                        parts: Vec::new(),
                    })
                })
                .collect(),
            ..PartFacts::default()
        },
    }
}

/// Mana-only cost facts for an optional resolution payment.
pub(super) fn mana_cost_facts(mana: vellum_card::ManaCost) -> Option<CostFacts> {
    mana_text(mana).map(|mana| CostFacts {
        mana: Some(mana),
        parts: Vec::new(),
    })
}
