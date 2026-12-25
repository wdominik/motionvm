//! Launch inputs declared by an opened game and validated before startup.

use crate::{AudioConfig, LocalDateTime, Result};
use std::collections::{BTreeMap, BTreeSet};

/// A boolean player option, declared by the opened game rather than a roster.
#[derive(Debug, Clone, Copy)]
pub struct LaunchSwitch {
    /// Lowercase ASCII words separated by single hyphens; the CLI adds `--`.
    pub key: &'static str,
    /// A short name for the player.
    pub label: &'static str,
    /// What enabling the option does.
    pub help: &'static str,
    /// The value when the caller provides no override.
    pub default: bool,
}

/// Values for the declared boolean options.
pub type LaunchValues = BTreeMap<String, bool>;

/// Which parts of a game's sound are heard. The default is all of it.
///
/// This is about listening and nothing else: the game asks for every sound
/// it would, and waits as long for one, whether it is heard or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Audible {
    /// The music, with every voice of a song, the digital ones too.
    pub music: bool,
    /// The digital sounds a game plays beside its music: effects and speech.
    pub effects: bool,
}

impl Default for Audible {
    fn default() -> Self {
        Self {
            music: true,
            effects: true,
        }
    }
}

/// Inputs fixed before the first startup command. The PCM sink is passed
/// separately so a device cannot affect the simulation configuration.
#[non_exhaustive]
#[derive(Debug, Clone, Default)]
pub struct StartConfig {
    /// Civil start anchor; the default is 2000-01-01 at local noon for headless runs.
    pub local_time: LocalDateTime,
    /// Render rate and maximum audio-service interval.
    pub audio: AudioConfig,
    /// Which parts of the sound are rendered to be heard.
    pub audible: Audible,
    /// Validated values, including defaults for every declared switch.
    pub switches: LaunchValues,
}

impl StartConfig {
    /// Validates declarations and overrides, preserving defaults. Unknown and
    /// duplicate overrides are errors even when their values agree.
    pub fn new<'a>(
        local_time: LocalDateTime,
        declared: &[LaunchSwitch],
        overrides: impl IntoIterator<Item = (&'a str, bool)>,
    ) -> Result<Self> {
        let mut switches = LaunchValues::new();
        for switch in declared {
            if !switch.key.split('-').all(|word| {
                !word.is_empty()
                    && word
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            }) || !switch.key.starts_with(|c: char| c.is_ascii_lowercase())
            {
                return Err(format!("invalid launch switch key {:?}", switch.key).into());
            }
            if switches
                .insert(switch.key.to_owned(), switch.default)
                .is_some()
            {
                return Err(format!("duplicate launch switch --{}", switch.key).into());
            }
        }
        let mut seen = BTreeSet::new();
        for (key, value) in overrides {
            let Some(slot) = switches.get_mut(key) else {
                return Err(format!("unknown option --{key}").into());
            };
            if !seen.insert(key) {
                return Err(format!("duplicate option --{key}").into());
            }
            *slot = value;
        }
        Ok(Self {
            local_time,
            audio: AudioConfig::default(),
            audible: Audible::default(),
            switches,
        })
    }

    /// Checks a config at a family's front door, also for callers that build
    /// or edit its public values directly. Missing entries use defaults.
    pub fn validate(&self, declared: &[LaunchSwitch]) -> Result<()> {
        Self::new(
            self.local_time,
            declared,
            self.switches.iter().map(|(k, v)| (k.as_str(), *v)),
        )
        .map(|_| ())
    }
}
