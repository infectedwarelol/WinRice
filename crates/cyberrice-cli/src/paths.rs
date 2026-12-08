use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cyberrice_core::StateLayout;
use cyberrice_theme_gen::Destination;

const ROOT_OVERRIDE_VARIABLE: &str = "CYBERRICE_ROOT";

#[derive(Debug, Clone)]
pub struct UserPaths {
    pub home: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub bin: PathBuf,
    pub state: StateLayout,
    pub repository: PathBuf,
}

impl UserPaths {
    pub fn discover() -> Result<Self> {
        let home = dirs::home_dir().context("cannot determine the home directory")?;
        let config = dirs::config_dir().context("cannot determine the config directory")?;
        let data = dirs::data_dir().context("cannot determine the data directory")?;
        let bin = dirs::executable_dir().unwrap_or_else(|| home.join(".local").join("bin"));
        let repository = std::env::var_os(ROOT_OVERRIDE_VARIABLE)
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".."));
        let repository = repository.canonicalize().unwrap_or(repository);
        let state = StateLayout {
            home: home.clone(),
            state_root: data.join("cyberrice"),
        };
        Ok(UserPaths {
            home,
            config,
            data,
            bin,
            state,
            repository,
        })
    }

    pub fn assets(&self) -> PathBuf {
        self.repository.join("assets")
    }

    pub fn shipped_palette(&self) -> PathBuf {
        self.repository.join("palette.toml")
    }

    pub fn user_palette(&self) -> PathBuf {
        self.config.join("cyberrice").join("palette.toml")
    }

    pub fn palette(&self) -> PathBuf {
        let user_palette = self.user_palette();
        if user_palette.is_file() {
            return user_palette;
        }
        self.shipped_palette()
    }

    pub fn mode_file(&self) -> PathBuf {
        self.config.join("cyberrice").join("mode")
    }

    pub fn helper(&self) -> PathBuf {
        self.bin.join("cyberrice")
    }

    pub fn wallpapers(&self) -> PathBuf {
        self.data.join("cyberrice").join("wallpapers")
    }

    pub fn wallpaper_state(&self) -> PathBuf {
        self.state.state_root.join("state").join("wallpaper")
    }

    pub fn plasmoids(&self) -> PathBuf {
        self.data.join("plasma").join("plasmoids")
    }

    pub fn look_and_feel(&self) -> PathBuf {
        self.data.join("plasma").join("look-and-feel")
    }

    pub fn sddm_stage(&self) -> PathBuf {
        self.data.join("cyberrice").join("sddm").join("cyberrice")
    }

    pub fn config_file(&self, name: &str) -> PathBuf {
        self.config.join(name)
    }

    pub fn resolve(&self, destination: &Destination) -> PathBuf {
        match destination {
            Destination::Config(relative) => self.config.join(relative),
            Destination::Data(relative) => self.data.join(relative),
            Destination::Home(relative) => self.home.join(relative),
        }
    }
}
