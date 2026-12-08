//! "compartilhar": a photo or video goes to another app. Email attaches it
//! (`mosaic-mail mailto:?attach=…`); Bluetooth sends it to a nearby device
//! (`bluetooth-sendto`). Only what is installed is offered.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Target {
    pub id: &'static str,
    pub name: &'static str,
}

/// Every target with the program it needs.
const TARGETS: [(Target, &str); 2] = [
    (Target { id: "email", name: "Email" }, "mosaic-mail"),
    (Target { id: "bluetooth", name: "Bluetooth" }, "bluetooth-sendto"),
];

/// Percent-encoding for a mailto: query value (RFC 3986 unreserved stay).
pub fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The command that shares `path` through `target`.
pub fn command_for(target: &str, path: &str) -> Option<Vec<String>> {
    match target {
        "email" => Some(vec!["mosaic-mail".into(), format!("mailto:?attach={}", percent_encode(path))]),
        "bluetooth" => Some(vec!["bluetooth-sendto".into(), path.into()]),
        _ => None,
    }
}

/// The targets whose program `is_installed` finds.
pub fn available(is_installed: impl Fn(&str) -> bool) -> Vec<Target> {
    TARGETS.iter().filter(|(_, program)| is_installed(program)).map(|(t, _)| t.clone()).collect()
}

fn in_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(program).is_file()))
        .unwrap_or(false)
}

pub fn installed_targets() -> Vec<Target> {
    available(in_path)
}

pub fn share(target: &str, path: &str) -> bool {
    let Some(command) = command_for(target, path) else { return false };
    std::process::Command::new(&command[0]).args(&command[1..]).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_attaches_the_file() {
        assert_eq!(
            command_for("email", "/home/ana/Imagens/Férias 1.jpg").unwrap(),
            vec!["mosaic-mail".to_string(), "mailto:?attach=/home/ana/Imagens/F%C3%A9rias%201.jpg".to_string()]
        );
    }

    #[test]
    fn bluetooth_sends_the_file() {
        assert_eq!(command_for("bluetooth", "/a.jpg").unwrap(), vec!["bluetooth-sendto".to_string(), "/a.jpg".to_string()]);
        assert_eq!(command_for("fax", "/a.jpg"), None);
    }

    #[test]
    fn only_installed_targets_are_offered() {
        let names: Vec<&str> = available(|p| p == "mosaic-mail").iter().map(|t| t.name).collect();
        assert_eq!(names, vec!["Email"]);
        assert!(available(|_| false).is_empty());
    }

    #[test]
    fn reserved_characters_are_encoded() {
        assert_eq!(percent_encode("a&b=c?d#"), "a%26b%3Dc%3Fd%23");
    }
}
