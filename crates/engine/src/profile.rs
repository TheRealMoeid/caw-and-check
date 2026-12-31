//! Engine strength profiles and their registry.
//!
//! Profiles describe engine configuration only. They never contain a
//! character id, artwork, dialogue, coach name or display rating. [`LevelId`]
//! (1–30) is a separate optional label on a profile so a future ladder can map
//! numbered levels to profiles without changing this crate's search code.
//!
//! The only registered built-in profile in this milestone is the unnumbered
//! `preview-baseline` opponent.

use std::collections::BTreeMap;

use caw_and_check_engine_protocol::{LevelId, MAX_SEARCH_DEPTH, ProfileId, SearchLimits};

/// Identifier of the unnumbered preview baseline profile.
pub const BASELINE_PROFILE_ID: &str = "preview-baseline";

/// Default limits for the preview baseline.
///
/// These are configuration, not a rating claim. They are re-evaluated against
/// benchmark evidence rather than being treated as difficulty levels.
pub const BASELINE_DEFAULT_LIMITS: SearchLimits =
    SearchLimits::new(Some(8), Some(1_500_000), Some(400), Some(1_200));

/// A single engine configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    id: ProfileId,
    level: Option<LevelId>,
    description: &'static str,
    default_limits: SearchLimits,
}

impl Profile {
    /// Creates a profile with explicit identity, optional numbered level and
    /// default search limits.
    pub fn new(
        id: ProfileId,
        level: Option<LevelId>,
        description: &'static str,
        default_limits: SearchLimits,
    ) -> Self {
        Self {
            id,
            level,
            description,
            default_limits,
        }
    }

    /// Stable profile identifier.
    pub fn id(&self) -> &ProfileId {
        &self.id
    }

    /// Numbered ladder level, if this profile represents one.
    ///
    /// The preview baseline intentionally returns `None`.
    pub const fn level(&self) -> Option<LevelId> {
        self.level
    }

    /// Short non-localized description for diagnostics.
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Default limits inherited by request fields set to `None`.
    pub const fn default_limits(&self) -> SearchLimits {
        self.default_limits
    }
}

/// Why a profile could not be registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    /// Another profile already uses this id.
    DuplicateId(ProfileId),
    /// A profile with this numbered level is already registered.
    DuplicateLevel(LevelId),
    /// The profile's default limits are invalid.
    InvalidDefaultLimits(&'static str),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(formatter, "duplicate profile id {id}"),
            Self::DuplicateLevel(level) => write!(formatter, "duplicate level {level}"),
            Self::InvalidDefaultLimits(reason) => {
                write!(formatter, "invalid profile default limits: {reason}")
            }
        }
    }
}

impl std::error::Error for ProfileError {}

/// Registry of implemented engine profiles.
///
/// Only profiles actually implemented and deliberately registered appear
/// here. The built-in registry contains one unnumbered preview profile; it is
/// not a 30-level ladder.
#[derive(Debug, Clone)]
pub struct ProfileRegistry {
    by_id: BTreeMap<ProfileId, Profile>,
    by_level: BTreeMap<LevelId, ProfileId>,
}

impl ProfileRegistry {
    /// An empty registry.
    pub fn empty() -> Self {
        Self {
            by_id: BTreeMap::new(),
            by_level: BTreeMap::new(),
        }
    }

    /// The built-in registry containing only the preview baseline.
    pub fn builtin() -> Self {
        let mut registry = Self::empty();
        let baseline = Profile::new(
            ProfileId::new(BASELINE_PROFILE_ID).expect("built-in profile id is valid"),
            None,
            "Unnumbered preview baseline: iterative-deepening alpha-beta with quiescence and classical evaluation.",
            BASELINE_DEFAULT_LIMITS,
        );
        registry
            .register(baseline)
            .expect("built-in baseline profile is valid and unique");
        registry
    }

    /// Registers a profile, rejecting duplicate ids or numbered levels.
    pub fn register(&mut self, profile: Profile) -> Result<(), ProfileError> {
        validate_default_limits(profile.default_limits)?;
        if self.by_id.contains_key(&profile.id) {
            return Err(ProfileError::DuplicateId(profile.id.clone()));
        }
        if let Some(level) = profile.level {
            if self.by_level.contains_key(&level) {
                return Err(ProfileError::DuplicateLevel(level));
            }
            self.by_level.insert(level, profile.id.clone());
        }
        self.by_id.insert(profile.id.clone(), profile);
        Ok(())
    }

    /// Looks up a profile by id.
    pub fn get(&self, id: &ProfileId) -> Option<&Profile> {
        self.by_id.get(id)
    }

    /// Looks up a numbered level's profile.
    pub fn for_level(&self, level: LevelId) -> Option<&Profile> {
        self.by_level.get(&level).and_then(|id| self.by_id.get(id))
    }

    /// Iterates over registered profiles in stable id order.
    pub fn iter(&self) -> impl Iterator<Item = &Profile> {
        self.by_id.values()
    }

    /// Number of registered profiles.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Whether no profiles are registered.
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

fn validate_default_limits(limits: SearchLimits) -> Result<(), ProfileError> {
    if let Some(depth) = limits.max_depth
        && depth > MAX_SEARCH_DEPTH
    {
        return Err(ProfileError::InvalidDefaultLimits(
            "max_depth exceeds protocol maximum",
        ));
    }
    if let (Some(soft), Some(hard)) = (limits.soft_time_ms, limits.hard_time_ms)
        && soft > hard
    {
        return Err(ProfileError::InvalidDefaultLimits(
            "soft_time_ms exceeds hard_time_ms",
        ));
    }
    Ok(())
}

/// Fully resolved per-request limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedLimits {
    /// Maximum iterative-deepening depth.
    pub max_depth: u8,
    /// Optional hard node ceiling.
    pub max_nodes: Option<u64>,
    /// Optional soft time budget in milliseconds.
    pub soft_time_ms: Option<u64>,
    /// Optional hard deadline in milliseconds.
    pub hard_time_ms: Option<u64>,
}

/// Resolves request overrides against profile defaults and validates the
/// result.
pub fn resolve_limits(
    defaults: SearchLimits,
    requested: SearchLimits,
) -> Result<ResolvedLimits, &'static str> {
    let max_depth = requested
        .max_depth
        .or(defaults.max_depth)
        .ok_or("no max_depth in request or profile default")?;
    if max_depth > MAX_SEARCH_DEPTH {
        return Err("max_depth exceeds protocol maximum");
    }

    let max_nodes = requested.max_nodes.or(defaults.max_nodes);
    let soft_time_ms = requested.soft_time_ms.or(defaults.soft_time_ms);
    let hard_time_ms = requested.hard_time_ms.or(defaults.hard_time_ms);
    if let (Some(soft), Some(hard)) = (soft_time_ms, hard_time_ms)
        && soft > hard
    {
        return Err("soft_time_ms exceeds hard_time_ms");
    }

    Ok(ResolvedLimits {
        max_depth,
        max_nodes,
        soft_time_ms,
        hard_time_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use caw_and_check_engine_protocol::{MAX_LEVEL, MIN_LEVEL};

    #[test]
    fn builtin_registry_has_only_the_unnumbered_baseline() {
        let registry = ProfileRegistry::builtin();
        assert_eq!(registry.len(), 1);
        let baseline = registry
            .get(&ProfileId::new(BASELINE_PROFILE_ID).unwrap())
            .unwrap();
        assert_eq!(baseline.level(), None);
        assert!(baseline.description().contains("Unnumbered preview"));
        assert!(registry.get(&ProfileId::new("level-1").unwrap()).is_none());
    }

    #[test]
    fn numbered_levels_one_through_thirty_are_supported_by_the_model() {
        for number in MIN_LEVEL..=MAX_LEVEL {
            let level = LevelId::new(number).unwrap();
            let id = ProfileId::new(format!("test-level-{number}")).unwrap();
            let profile = Profile::new(
                id.clone(),
                Some(level),
                "test profile",
                BASELINE_DEFAULT_LIMITS,
            );
            let mut registry = ProfileRegistry::empty();
            registry.register(profile).unwrap();
            let stored = registry.for_level(level).unwrap();
            assert_eq!(stored.id(), &id);
            assert_eq!(stored.level(), Some(level));
        }
    }

    #[test]
    fn duplicate_ids_levels_and_invalid_defaults_are_rejected() {
        let id = ProfileId::new("one").unwrap();
        let level = LevelId::new(5).unwrap();
        let profile = Profile::new(id.clone(), Some(level), "one", BASELINE_DEFAULT_LIMITS);
        let mut registry = ProfileRegistry::empty();
        registry.register(profile.clone()).unwrap();
        assert!(matches!(
            registry.register(profile),
            Err(ProfileError::DuplicateId(_))
        ));

        let other_id = ProfileId::new("other").unwrap();
        let duplicate_level = Profile::new(other_id, Some(level), "two", BASELINE_DEFAULT_LIMITS);
        assert_eq!(
            registry.register(duplicate_level),
            Err(ProfileError::DuplicateLevel(level))
        );

        let bad = Profile::new(
            ProfileId::new("bad").unwrap(),
            None,
            "bad",
            SearchLimits::new(Some(MAX_SEARCH_DEPTH + 1), None, None, None),
        );
        assert!(matches!(
            ProfileRegistry::empty().register(bad),
            Err(ProfileError::InvalidDefaultLimits(_))
        ));

        let bad_times = Profile::new(
            ProfileId::new("bad-times").unwrap(),
            None,
            "bad",
            SearchLimits::new(Some(2), None, Some(20), Some(10)),
        );
        assert!(matches!(
            ProfileRegistry::empty().register(bad_times),
            Err(ProfileError::InvalidDefaultLimits(_))
        ));
    }

    #[test]
    fn request_fields_override_profile_defaults_and_zero_is_explicit() {
        let defaults = SearchLimits::new(Some(6), Some(1000), Some(200), Some(800));
        let resolved = resolve_limits(
            defaults,
            SearchLimits::new(Some(0), Some(0), Some(0), Some(0)),
        )
        .unwrap();
        assert_eq!(
            resolved,
            ResolvedLimits {
                max_depth: 0,
                max_nodes: Some(0),
                soft_time_ms: Some(0),
                hard_time_ms: Some(0),
            }
        );
        let inherited = resolve_limits(defaults, SearchLimits::default()).unwrap();
        assert_eq!(inherited.max_depth, 6);
        assert_eq!(inherited.max_nodes, Some(1000));
        assert!(
            resolve_limits(defaults, SearchLimits::new(None, None, Some(10), Some(5))).is_err()
        );
        assert!(
            resolve_limits(
                defaults,
                SearchLimits::new(Some(MAX_SEARCH_DEPTH + 1), None, None, None)
            )
            .is_err()
        );
    }
}
