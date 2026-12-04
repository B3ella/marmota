use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::fs::File;
use std::io::prelude::*;

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub template: String,
    pub symlink: String,
    pub archive: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            template: expand_tilde("~/Notes/templates/dnt.md"),
            symlink: expand_tilde("~/Notes/daily-note.md"),
            archive: expand_tilde("~/Notes/daily-note/"),
        }
    }
}

pub fn get_config(config_path: &str) -> Config {
    let config_path = expand_tilde(config_path);
    let config_path_exists = fs::exists(&config_path).unwrap_or(false);

    if !config_path_exists {
        println!("no file found at {config_path}, Creating default config instead");
        create_default_config_file(&config_path);

        return Config::default();
    }

    let config_file = read_file(&config_path);
    let mut config: Config = toml::from_str(&config_file).expect("could not parse config file");

    if !config.archive.ends_with('/') {
        config.archive += "/";
    }

    config
}

fn create_default_config_file(config_path: &str) {
    let mut file = match File::create(&config_path) {
        Err(_) => {
            println!("failed to create config file. Proceding either way");
            return;
        }
        Ok(file) => file,
    };
    let default_config = match toml::to_string(&Config::default()) {
        Err(_) => {
            println!("could not serielize default config. Proceding either way");
            return;
        }
        Ok(default_config) => default_config,
    };
    match file.write_all(default_config.as_bytes()) {
        Err(_) => println!("failed to write to default config. Proceding either way"),
        Ok(_) => println!("Default config created. Proceding"),
    };
}

fn read_file(path: &str) -> String {
    let file = File::open(path);
    let mut contents = String::new();
    let _ = file
        .expect("Failed to read file {}")
        .read_to_string(&mut contents);
    contents
}

fn expand_tilde(string: &str) -> String {
    let home = env::var("HOME").expect("Stirng contains ~ but variable HOME is not set");
    string.replace('~', &home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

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
        let config = get_config(&temp_path("missing"));
        let home = env::var("HOME").unwrap();

        assert_eq!(config.template, format!("{home}/Notes/templates/dnt.md"));
        assert_eq!(config.symlink, format!("{home}/Notes/daily-note.md"));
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

        let config = get_config(&path);
        assert_eq!(config.template, "/tmp/template.md");
        assert_eq!(config.symlink, "/tmp/today.md");
        assert_eq!(config.archive, "/tmp/archive/");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn omitted_values_fall_back_to_defaults() {
        let path = temp_path("partial");
        fs::write(&path, "template='/tmp/custom-template.md'\n").unwrap();

        let config = get_config(&path);
        let home = env::var("HOME").unwrap();
        assert_eq!(config.template, "/tmp/custom-template.md");
        assert_eq!(config.symlink, format!("{home}/Notes/daily-note.md"));
        assert_eq!(config.archive, format!("{home}/Notes/daily-note/"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn works_with_or_without_trailling_separators() {
        let path1 = temp_path("partial");
        fs::write(&path1, "archive='~/Notes/daily-note/'").unwrap();
        let config1 = get_config(&path1);

        let path2 = temp_path("partial");
        fs::write(&path2, "archive='~/Notes/daily-note'").unwrap();
        let config2 = get_config(&path2);

        assert_eq!(config1.archive, config2.archive);
    }
    #[test]
    fn can_create_config() {
        let path = temp_path("non_existent");
        let config = get_config(&path);
        let home = env::var("HOME").unwrap();

        assert_eq!(config.template, format!("{home}/Notes/templates/dnt.md"));
        assert_eq!(config.symlink, format!("{home}/Notes/daily-note.md"));
        assert_eq!(config.archive, format!("{home}/Notes/daily-note/"));

        assert!(fs::exists(&path).unwrap());
    }
}
