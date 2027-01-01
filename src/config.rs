use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub template: String,
    pub symlink: Option<String>,
    pub archive: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            template: "~/Notes/templates/dnt.md".to_string(),
            symlink: None,
            archive: "~/Notes/daily-note/".to_string(),
        }
    }
}

pub fn get_config(config_path: &str) -> Result<Config, String> {
    get_config_with_home(config_path, &|| env::var("HOME").ok())
}

fn get_config_with_home(
    config_path: &str,
    home: &impl Fn() -> Option<String>,
) -> Result<Config, String> {
    let config_path = expand_tilde(config_path, home)?;
    let config_path_exists = fs::exists(&config_path).unwrap_or(false);

    if !config_path_exists {
        let config = resolve_paths(Config::default(), home)?;
        println!("no file found at {config_path}, Creating default config instead");
        create_default_config_file(&config_path, &config);

        return Ok(config);
    }

    let Ok(mut file) = File::open(&config_path) else {
        println!("Failed to open config file at {config_path}. Using default config instead");
        return resolve_paths(Config::default(), home);
    };
    let mut config_file = String::new();
    let Ok(_) = file.read_to_string(&mut config_file) else {
        println!("Failed to read config file at {config_path}. Using default config instead");
        return resolve_paths(Config::default(), home);
    };

    let Ok(config) = toml::from_str::<Config>(&config_file) else {
        println!("could not parse config file. Using default config instead");
        return resolve_paths(Config::default(), home);
    };

    resolve_paths(config, home)
}

fn resolve_paths(mut config: Config, home: &impl Fn() -> Option<String>) -> Result<Config, String> {
    if !config.archive.ends_with('/') {
        config.archive += "/";
    }
    config.archive = expand_tilde(&config.archive, home)?;
    config.template = expand_tilde(&config.template, home)?;
    config.symlink = config
        .symlink
        .map(|path| expand_tilde(&path, home))
        .transpose()?;

    Ok(config)
}

fn expand_tilde(path: &str, home: &impl Fn() -> Option<String>) -> Result<String, String> {
    let Some(suffix) = path
        .strip_prefix('~')
        .filter(|suffix| suffix.is_empty() || suffix.starts_with('/'))
    else {
        return Ok(path.to_owned());
    };
    let home = home()
        .filter(|home| !home.is_empty())
        .ok_or_else(|| format!("Cannot expand '{path}': HOME is not set or is empty"))?;
    Ok(format!("{home}{suffix}"))
}

fn create_default_config_file(config_path: &str, config: &Config) {
    if let Some(directory) = Path::new(config_path).parent() {
        if let Err(error) = fs::create_dir_all(directory) {
            println!(
                "failed to create config directory {}: {error}. Using default config instead",
                directory.display()
            );
            return;
        }
    }
    let Ok(mut file) = File::create(config_path) else {
        println!("failed to create config file. Proceding either way");
        return;
    };
    let Ok(default_config) = toml::to_string(config) else {
        println!("could not serielize default config. Proceding either way");
        return;
    };
    match file.write_all(default_config.as_bytes()) {
        Err(_) => println!("failed to write to default config. Proceding either way"),
        Ok(()) => println!("Default config created. Proceding"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::time::{SystemTime, UNIX_EPOCH};

    const HOME: &str = "/test-home";

    fn load(path: &str) -> Config {
        get_config_with_home(path, &|| Some(HOME.to_owned())).unwrap()
    }

    fn temp_path(label: &str) -> String {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir()
            .join(format!(
                "marmota-config-{label}-{}-{nonce}",
                std::process::id()
            ))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn missing_config_uses_defaults() {
        let config = load(&temp_path("missing"));
        let home = HOME;

        assert_eq!(config.template, format!("{home}/Notes/templates/dnt.md"));
        assert_eq!(config.symlink, None);
        assert_eq!(config.archive, format!("{home}/Notes/daily-note/"));
    }

    #[test]
    fn reads_all_config_values_and_trims_whitespace() {
        let path = temp_path("complete");
        fs::write(
            &path,
            " template = '/tmp/template.md' \nsymlink='/tmp/today.md'\n archive = '/tmp/archive/' \n",
        )
        .unwrap();

        let config = load(&path);
        assert_eq!(config.template, "/tmp/template.md");
        assert_eq!(config.symlink, Some("/tmp/today.md".to_string()));
        assert_eq!(config.archive, "/tmp/archive/");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn omitted_values_fall_back_to_defaults() {
        let path = temp_path("partial");
        fs::write(&path, "template='/tmp/custom-template.md'\n").unwrap();

        let config = load(&path);
        let home = HOME;
        assert_eq!(config.template, "/tmp/custom-template.md");
        assert_eq!(config.symlink, None);
        assert_eq!(config.archive, format!("{home}/Notes/daily-note/"));
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn can_parse_symlink() {
        let path = temp_path("partial");
        fs::write(&path, "symlink='/tmp/today.md'").unwrap();
        let config = load(&path);

        assert_eq!(config.symlink, Some("/tmp/today.md".to_string()));
    }

    #[test]
    fn works_with_or_without_trailling_separators() {
        let path1 = temp_path("partial");
        fs::write(&path1, "archive='~/Notes/daily-note/'").unwrap();
        let config1 = load(&path1);

        let path2 = temp_path("partial");
        fs::write(&path2, "archive='~/Notes/daily-note'").unwrap();
        let config2 = load(&path2);

        assert_eq!(config1.archive, config2.archive);
    }
    #[test]
    fn can_create_config() {
        let path = temp_path("non_existent");
        let config = load(&path);
        let home = HOME;

        assert_eq!(config.template, format!("{home}/Notes/templates/dnt.md"));
        assert_eq!(config.symlink, None);
        assert_eq!(config.archive, format!("{home}/Notes/daily-note/"));

        assert!(fs::exists(&path).unwrap());
    }
    #[test]
    fn creates_missing_parent_directories_of_the_config() {
        let dir = temp_path("missing-parents");
        let path = format!("{dir}/nested/config");

        let _ = load(&path);

        let written = fs::read_to_string(&path).unwrap();
        let written: Config = toml::from_str(&written).unwrap();
        assert_eq!(written.template, format!("{HOME}/Notes/templates/dnt.md"));
        assert_eq!(written.symlink, None);
        assert_eq!(written.archive, format!("{HOME}/Notes/daily-note/"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn uses_defaults_when_the_config_directory_cannot_be_created() {
        let file = temp_path("file-as-parent");
        fs::write(&file, "keep this file").unwrap();

        let config = load(&format!("{file}/config"));

        assert_eq!(config.archive, format!("{HOME}/Notes/daily-note/"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "keep this file");
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn can_expand_tildes() {
        let path = temp_path("complete");
        fs::write(
            &path,
            " template = '~/template.md' \nsymlink='~/today.md'\n archive = '~/archive/' \n",
        )
        .unwrap();

        let config = load(&path);
        let home = HOME;

        assert_eq!(config.template, format!("{home}/template.md"));
        assert_eq!(config.symlink, Some(format!("{home}/today.md")));
        assert_eq!(config.archive, format!("{home}/archive/"));

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn expands_only_a_complete_leading_tilde_component() {
        let home = || Some(HOME.to_owned());
        assert_eq!(expand_tilde("~", &home).unwrap(), HOME);
        assert_eq!(expand_tilde("~/a~b", &home).unwrap(), format!("{HOME}/a~b"));
        for literal in ["~someone", "/tmp/a~b", "relative/~/file", "~other/path"] {
            assert_eq!(expand_tilde(literal, &home).unwrap(), literal);
        }
    }

    #[test]
    fn complete_literal_config_does_not_read_home() {
        let path = temp_path("literal");
        fs::write(
            &path,
            "template='/tmp/t~.md'\nsymlink='~someone/today.md'\narchive='notes/~/archive'\n",
        )
        .unwrap();

        let home_read = Cell::new(false);
        let config = get_config_with_home(&path, &|| {
            home_read.set(true);
            None
        })
        .unwrap();
        assert!(!home_read.get());
        assert_eq!(config.template, "/tmp/t~.md");
        assert_eq!(config.symlink.as_deref(), Some("~someone/today.md"));
        assert_eq!(config.archive, "notes/~/archive/");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn missing_or_empty_home_fails_before_creating_default_config() {
        for value in [None, Some(String::new())] {
            let home = || value.clone();
            assert!(expand_tilde("~", &home).is_err());
            assert!(expand_tilde("~/file", &home).is_err());

            let dir = temp_path("no-home");
            let path = format!("{dir}/nested/config");
            assert!(get_config_with_home(&path, &home).is_err());
            assert!(!Path::new(&dir).exists());
        }
    }

    #[test]
    fn omitted_default_path_requires_home() {
        let path = temp_path("partial-no-home");
        let contents = "template='/tmp/template.md'\n";
        fs::write(&path, contents).unwrap();
        assert!(get_config_with_home(&path, &|| None).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        fs::remove_file(path).unwrap();
    }
}
