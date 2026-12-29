//! Count and split validation shared by the sideboard editor, host and AI.

use std::collections::BTreeMap;

use vellum_messages::Msg;

use crate::match_play::{CardCounts, DeckSplit, SideboardConstraints, SideboardError};

/// The five basic cards offered for a match-only shortage, in display and mana color order.
pub use vellum_kernel::chosen::BASIC_LAND_TYPES as MATCH_BASICS;

type Counts = BTreeMap<String, u8>;

/// One seat's authoritative post-settlement pool, before any match-only basics are added.
/// All input rows use canonical card names.
#[derive(Clone, Debug)]
pub struct SideboardPool {
    main: Counts,
    owned: Counts,
    count: u16,
    constraints: SideboardConstraints,
}

/// The editable split and its current count validation, even when Done would be refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideboardPreview {
    pub split: DeckSplit,
    pub basic_additions: CardCounts,
    pub main_count: u16,
    pub sideboard_count: u16,
    pub error: Option<SideboardError>,
}

/// A legal split and the authorized basic additions to record with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideboardCommit {
    pub split: DeckSplit,
    pub basic_additions: CardCounts,
}

impl SideboardPool {
    /// Builds a pool from both piles, which need not yet meet the submitted size limits.
    pub fn new(
        opening: &DeckSplit,
        min_main: u16,
        max_sideboard: u16,
    ) -> Result<Self, SideboardError> {
        let main = counts(&opening.main)?;
        let mut owned = main.clone();
        add_rows(&mut owned, &opening.sideboard)?;
        let count = total(&owned)?;
        Ok(Self {
            main,
            owned,
            count,
            constraints: SideboardConstraints {
                min_main,
                max_sideboard,
                basic_land_deficit: min_main.saturating_sub(count),
            },
        })
    }

    pub fn constraints(&self) -> SideboardConstraints {
        self.constraints
    }

    /// Derives the sideboard from the proposed main and owned cards. A count violation
    /// leaves the split visible. Malformed rows and cards outside the available pool
    /// cannot describe a split.
    pub fn preview(
        &self,
        main: &[(u8, String)],
        basic_additions: &[(u8, String)],
    ) -> Result<SideboardPreview, SideboardError> {
        let limits = self.constraints;
        let basics = counts(basic_additions)?;
        if !basics
            .keys()
            .all(|name| MATCH_BASICS.contains(&name.as_str()))
        {
            return Err(SideboardError::InvalidBasicLands {
                required: limits.basic_land_deficit,
            });
        }
        let mut available = self.owned.clone();
        for (name, &count) in &basics {
            add(&mut available, name, count)?;
        }
        let main = counts(main)?;
        total(&available)?;
        let sideboard = remainder(available, &main)?;
        let main_count = total(&main)?;
        let sideboard_count = total(&sideboard)?;
        let error = if total(&basics)? != limits.basic_land_deficit {
            Some(SideboardError::InvalidBasicLands {
                required: limits.basic_land_deficit,
            })
        } else if main_count < limits.min_main {
            Some(SideboardError::MainTooSmall {
                minimum: limits.min_main,
            })
        } else if sideboard_count > limits.max_sideboard {
            Some(SideboardError::SideboardTooLarge {
                maximum: limits.max_sideboard,
            })
        } else {
            None
        };
        Ok(SideboardPreview {
            split: DeckSplit {
                main: rows(main),
                sideboard: rows(sideboard),
            },
            basic_additions: rows(basics),
            main_count,
            sideboard_count,
            error,
        })
    }

    /// Checks all count limits before a split can be committed. The session also checks
    /// canonical names and whether both players' decks can be dealt together.
    pub fn validate(
        &self,
        main: &[(u8, String)],
        basic_additions: &[(u8, String)],
    ) -> Result<SideboardCommit, SideboardError> {
        let preview = self.preview(main, basic_additions)?;
        if let Some(error) = preview.error {
            return Err(error);
        }
        Ok(SideboardCommit {
            split: preview.split,
            basic_additions: preview.basic_additions,
        })
    }

    /// Keeps existing main cards and moves as few sideboard copies as the limits require,
    /// in canonical name order. The caller chooses the basic for any shortage.
    pub fn fallback(&self, basic: &str) -> Result<SideboardCommit, SideboardError> {
        let limits = self.constraints;
        let mut main = self.main.clone();
        let mut basic_additions = Vec::new();
        if limits.basic_land_deficit != 0 {
            let count = u8::try_from(limits.basic_land_deficit).map_err(|_| {
                SideboardError::InvalidBasicLands {
                    required: limits.basic_land_deficit,
                }
            })?;
            add(&mut main, basic, count)?;
            basic_additions.push((count, basic.to_owned()));
        }
        let needed_main = limits
            .min_main
            .max(self.count.saturating_sub(limits.max_sideboard));
        let mut needed = needed_main.saturating_sub(total(&main)?);
        for (name, count) in remainder(self.owned.clone(), &self.main)? {
            if needed == 0 {
                break;
            }
            let moved = count.min(needed.try_into().unwrap_or(u8::MAX));
            add(&mut main, &name, moved)?;
            needed -= u16::from(moved);
        }
        self.validate(&rows(main), &basic_additions)
    }
}

fn counts(rows: &[(u8, String)]) -> Result<Counts, SideboardError> {
    let mut counts = Counts::new();
    add_rows(&mut counts, rows)?;
    Ok(counts)
}

fn add_rows(counts: &mut Counts, rows: &[(u8, String)]) -> Result<(), SideboardError> {
    for (count, name) in rows {
        add(counts, name, *count)?;
    }
    Ok(())
}

fn add(counts: &mut Counts, name: &str, count: u8) -> Result<(), SideboardError> {
    let entry = counts.entry(name.to_owned()).or_default();
    *entry = entry
        .checked_add(count)
        .filter(|_| count > 0)
        .ok_or_else(|| SideboardError::InvalidCount {
            name: name.to_owned(),
        })?;
    Ok(())
}

fn remainder(mut pool: Counts, main: &Counts) -> Result<Counts, SideboardError> {
    for (name, &count) in main {
        let Some(available) = pool.get_mut(name) else {
            return Err(SideboardError::OutsidePool { name: name.clone() });
        };
        *available = available
            .checked_sub(count)
            .ok_or_else(|| SideboardError::OutsidePool { name: name.clone() })?;
    }
    pool.retain(|_, count| *count != 0);
    Ok(pool)
}

fn total(counts: &Counts) -> Result<u16, SideboardError> {
    counts.iter().try_fold(0_u16, |total, (name, &count)| {
        total
            .checked_add(u16::from(count))
            .ok_or_else(|| SideboardError::InvalidCount { name: name.clone() })
    })
}

fn rows(counts: Counts) -> CardCounts {
    counts
        .into_iter()
        .map(|(name, count)| (count, name))
        .collect()
}

impl SideboardError {
    /// The localized reason a split or submission could not be accepted.
    pub fn message(&self) -> Msg {
        match self {
            Self::Unavailable => Msg::error_sideboard_unavailable(),
            Self::Session { error } => Msg::error_cause(error.to_string()),
            Self::StaleMatch | Self::StaleGame => Msg::error_sideboard_stale(),
            Self::NotSideboarding => Msg::error_sideboard_closed(),
            Self::AlreadySubmitted => Msg::error_sideboard_locked(),
            Self::InvalidCount { name } => Msg::error_sideboard_count(name.clone()),
            Self::OutsidePool { name } => Msg::error_sideboard_pool(name.clone()),
            Self::MainTooSmall { minimum } => Msg::error_sideboard_main(i64::from(*minimum)),
            Self::SideboardTooLarge { maximum } => Msg::error_sideboard_size(i64::from(*maximum)),
            Self::InvalidBasicLands { required } => {
                Msg::error_sideboard_basics(i64::from(*required))
            }
            Self::Undealable { reason } => reason.clone(),
        }
    }
}
