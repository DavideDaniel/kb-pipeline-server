use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Root directory for all knowledge base data
    #[serde(default = "default_storage_path")]
    pub storage_path: PathBuf,

    /// Minimum number of sources required to complete research
    #[serde(default = "default_min_sources")]
    pub min_sources_for_vetting: i32,

    /// Minimum confidence score (0-100) required to complete vetting
    #[serde(default = "default_min_confidence")]
    pub min_confidence_for_refinement: i32,

    /// Days before an item is considered stale
    #[serde(default = "default_stale_threshold")]
    pub stale_threshold_days: i32,

    /// Logging level (error, warn, info, debug, trace)
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

fn default_storage_path() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join("knowledge-base"))
        .unwrap_or_else(|| PathBuf::from("./knowledge-base"))
}

fn default_min_sources() -> i32 {
    2
}

fn default_min_confidence() -> i32 {
    70
}

fn default_stale_threshold() -> i32 {
    7
}

fn default_log_level() -> String {
    "info".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Config {
            storage_path: default_storage_path(),
            min_sources_for_vetting: default_min_sources(),
            min_confidence_for_refinement: default_min_confidence(),
            stale_threshold_days: default_stale_threshold(),
            log_level: default_log_level(),
        }
    }
}

impl Config {
    /// Load configuration from the default path or create default config
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::config_path();

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Config::default())
        }
    }

    /// Get the path to the configuration file
    pub fn config_path() -> PathBuf {
        dirs::home_dir()
            .map(|h| h.join(".kb-pipeline").join("config.toml"))
            .unwrap_or_else(|| PathBuf::from("./config.toml"))
    }

    /// Get the path to the SQLite database
    pub fn database_path(&self) -> PathBuf {
        self.storage_path.join("registry.db")
    }

    /// Get the path to the raw files folder
    pub fn raw_path(&self) -> PathBuf {
        self.storage_path.join("raw")
    }

    /// Get the path to the vetted files folder
    pub fn vetted_path(&self) -> PathBuf {
        self.storage_path.join("vetted")
    }

    /// Get the path to the published files folder
    pub fn published_path(&self) -> PathBuf {
        self.storage_path.join("published")
    }

    /// Get path for a specific folder name
    pub fn folder_path(&self, folder: &str) -> PathBuf {
        self.storage_path.join(folder)
    }

    /// Initialize storage directories
    pub fn init_storage(&self) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.storage_path)?;
        std::fs::create_dir_all(self.raw_path())?;
        std::fs::create_dir_all(self.vetted_path())?;
        std::fs::create_dir_all(self.published_path())?;
        Ok(())
    }

    /// Save configuration to the default path
    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }

    /// Generate a default config file content for documentation
    pub fn default_toml() -> String {
        let config = Config::default();
        toml::to_string_pretty(&config).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.min_sources_for_vetting, 2);
        assert_eq!(config.min_confidence_for_refinement, 70);
        assert_eq!(config.stale_threshold_days, 7);
    }

    #[test]
    fn test_paths() {
        let config = Config::default();
        assert!(config.database_path().ends_with("registry.db"));
        assert!(config.raw_path().ends_with("raw"));
        assert!(config.vetted_path().ends_with("vetted"));
        assert!(config.published_path().ends_with("published"));
    }
}
