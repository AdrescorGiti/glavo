use std::env;
use std::fs;
use std::process::Command;
use std::sync::{Arc, RwLock};
use std::thread;
use dirs::home_dir;
use regex::Regex;
use crate::distro::get_presets;

pub struct T9Engine {
    pub dictionary: Arc<RwLock<Vec<String>>>,
}

impl T9Engine {
    pub fn new() -> Self {
        let mut dict = Vec::new();
        dict.extend(get_presets());

        if let Ok(path_var) = env::var("PATH") {
            for path in path_var.split(':') {
                if let Ok(entries) = fs::read_dir(path) {
                    for entry in entries.flatten() {
                        if let Ok(name) = entry.file_name().into_string() {
                            dict.push(name);
                        }
                    }
                }
            }
        }

        if let Some(mut home) = home_dir() {
            home.push(".bash_history");
            if let Ok(history) = fs::read_to_string(home) {
                for line in history.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        dict.push(trimmed.to_string());
                    }
                }
            }
        }

        dict.sort();
        dict.dedup();

        Self {
            dictionary: Arc::new(RwLock::new(dict)),
        }
    }

    // ТЕПЕРЬ ВОЗВРАЩАЕТ ДО 3-Х ВАРИАНТОВ, ЧЕМ БОЛЬШЕ БУКВ - ТЕМ ТОЧНЕЕ СУЖАЮТСЯ ВАРИАНТЫ
    pub fn get_completions(&self, input: &str) -> Vec<String> {
        if input.is_empty() {
            return Vec::new();
        }
        let dict = self.dictionary.read().unwrap();
        let mut matches = Vec::new();
        for word in dict.iter() {
            if word.starts_with(input) && word != input {
                matches.push(word.clone());
                if matches.len() == 3 {
                    break;
                }
            }
        }
        matches
    }

    pub fn learn_from_help(&self, base_command: String) {
        let dict_ref = self.dictionary.clone();
        
        thread::spawn(move || {
            let bin = base_command.split_whitespace().last().unwrap_or("").to_string();
            
            if let Ok(output) = Command::new(&bin).arg("--help").output() {
                let text = String::from_utf8_lossy(&output.stdout);
                let mut new_words = Vec::new();

                let flag_re = Regex::new(r"(--[a-zA-Z0-9-]+|-[a-zA-Z0-9])").unwrap();
                let subcmd_re = Regex::new(r"(?m)^\s+([a-z][a-z0-9-]{2,})\s").unwrap();

                for cap in flag_re.captures_iter(&text) {
                    new_words.push(format!("{} {}", base_command, &cap[1]));
                }
                for cap in subcmd_re.captures_iter(&text) {
                    new_words.push(format!("{} {}", base_command, &cap[1]));
                }

                if !new_words.is_empty() {
                    let mut dict = dict_ref.write().unwrap();
                    dict.extend(new_words);
                    dict.sort();
                    dict.dedup();
                }
            }
        });
    }
}
