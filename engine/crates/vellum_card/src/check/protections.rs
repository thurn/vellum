//! What the card table refuses of the protection an effect gives.

use super::{Checked, Malformed, Scope};
use crate::continuous::When;
use crate::effect::Objects;
use crate::{Filter, Protection, SparedAuras, Zone};

const NO_QUALITY: Malformed = Malformed::NotYet(
    "protection from a quality other than what an object is, who controls it, or that it is a spell",
);

impl Scope<'_> {
    /// Protection that a static ability gives.
    pub(super) const fn static_protection(self, protection: &Protection) -> Checked {
        match protection {
            Protection::ColorWords(_)
            | Protection::ChosenColor
            | Protection::ChosenName
            | Protection::PermanentsCastThisTurn
            | Protection::OutsideCommanderIdentity
            | Protection::ColorsOf(Objects::Those)
            | Protection::CardTypesOf(Objects::ExiledWithThis) => Ok(()),
            Protection::SourceChosenColor => Err(Malformed::NotYet(
                "a static ability that says the color its source chose as a resolving ability does",
            )),
            Protection::ColorlessOrChosenColor => Err(Malformed::NotYet(
                "a static ability that gives protection from colorless or a chosen color",
            )),
            Protection::ArtifactOrChosenColor => Err(Malformed::NotYet(
                "a static ability that gives protection from artifacts or a chosen color",
            )),
            Protection::From(filter) => quality(filter),
            Protection::ColorsOf(Objects::All {
                zone: Zone::Battlefield,
                filter,
            })
            | Protection::ManaValuesOf(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) => self.filter(filter),
            Protection::ManaValuesOf(_) => Err(Malformed::NotYet(
                "a static ability that gives protection from the mana values of anything but \
                 the permanents a filter accepts",
            )),
            Protection::ColorsOf(_) => Err(Malformed::NotYet(
                "a static ability that gives protection from the colors of anything but the \
                 permanents a filter accepts or the permanent that has it",
            )),
            Protection::CardTypesOf(_) => Err(Malformed::NotYet(
                "a static ability that gives protection from the card types of anything but the \
                 cards exiled with its permanent",
            )),
            Protection::Sparing(Protection::Sparing(..), _) => Err(Malformed::NotYet(
                "protection that spares two sets of Auras",
            )),
            Protection::Sparing(
                protection,
                SparedAuras::This | SparedAuras::All | SparedAuras::Yours,
            ) => self.static_protection(protection),
        }
    }

    /// A player's protection from a quality ([`crate::Governed::PlayerProtection`]) spares no
    /// Aura. It is read off the permanent whose static ability gives it. A resolving effect leaves
    /// no permanent to read, and keeps the colors or the targeted player it settled as it began, so
    /// those are the qualities it gives.
    pub(super) const fn player_protection(self, protection: &Protection, when: When) -> Checked {
        if !matches!(when, When::AsUsual) || matches!(protection, Protection::Sparing(..)) {
            return Err(Malformed::Rules);
        }
        if matches!(self.ability.kind(), crate::AbilityKind::Static) {
            return self.static_protection(protection);
        }
        if matches!(
            protection,
            Protection::ChosenColor | Protection::ColorWords(_)
        ) {
            Ok(())
        } else if let Some(target) = protection.settled_player() {
            self.players(target)
        } else {
            Err(Malformed::NotYet(
                "a resolving effect that gives a player protection from a quality other than colors \
                 or a targeted player",
            ))
        }
    }

    /// Protection that a resolving spell or ability gives. It has no permanent of its
    /// own that chose a value (except when the controller chooses a color or card type as
    /// the effect resolves), and no Aura that it could spare.
    pub(super) const fn resolved_protection(self, protection: &Protection) -> Checked {
        match protection {
            Protection::ColorWords(_)
            | Protection::ChosenColor
            | Protection::ColorlessOrChosenColor
            | Protection::ArtifactOrChosenColor
            | Protection::SourceChosenColor
            | Protection::OutsideCommanderIdentity
            | Protection::From(Filter::Chosen(crate::ChosenKind::CardType))
            | Protection::PermanentsCastThisTurn => Ok(()),
            Protection::ChosenName => Err(Malformed::NotYet(
                "a resolving effect that gives protection from a chosen name",
            )),
            Protection::From(filter) => match protection.settled_player() {
                Some(target) => self.players(target),
                None if filter.reads_chosen() => Err(Malformed::NotYet(
                    "a resolving effect that gives protection from what a permanent chose",
                )),
                None => quality(filter),
            },
            Protection::ColorsOf(objects) => self.objects(objects),
            Protection::CardTypesOf(_) => Err(Malformed::NotYet(
                "a resolving effect that gives protection from the card types of objects",
            )),
            Protection::ManaValuesOf(_) => Err(Malformed::NotYet(
                "a resolving effect that gives protection from the mana values of objects",
            )),
            Protection::Sparing(..) => Err(Malformed::NotYet(
                "a resolving effect that gives protection and doesn't remove an Aura",
            )),
        }
    }
}

const fn quality(filter: &Filter) -> Checked {
    if filter.is_source_quality() {
        Ok(())
    } else {
        Err(NO_QUALITY)
    }
}
