#![forbid(unsafe_code)]
//! SigmaOS-teamspeak: Voice chat server model.
//!
//! Real implementation: servers, channels, validation.
//! Replaces the 7-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    pub id: String,
    pub server_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamspeakError {
    EmptyServerName,
    DuplicateServer(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for TeamspeakError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyServerName => write!(f, "server name must not be empty"),
            Self::DuplicateServer(id) => write!(f, "duplicate server {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for TeamspeakError {}

pub struct Teamspeak {
    pub name: String,
    servers: BTreeMap<String, Server>,
    channels: BTreeMap<String, Channel>,
}

impl Teamspeak {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            servers: BTreeMap::new(),
            channels: BTreeMap::new(),
        }
    }

    pub fn add_server(&mut self, s: Server) -> Result<(), TeamspeakError> {
        if s.name.trim().is_empty() {
            return Err(TeamspeakError::EmptyServerName);
        }
        let id = s.id.clone();
        if self.servers.contains_key(&id) {
            return Err(TeamspeakError::DuplicateServer(id.clone()));
        }
        self.servers.insert(id, s);
        Ok(())
    }

    pub fn server_count(&self) -> usize {
        self.servers.len()
    }

    pub fn get_server(&self, id: &str) -> Option<&Server> {
        self.servers.get(id)
    }

    pub fn add_channel(&mut self, c: Channel) {
        self.channels.insert(c.id.clone(), c);
    }

    pub fn get_channel(&self, id: &str) -> Option<&Channel> {
        self.channels.get(id)
    }
    /// Iterate all server entries in id-sorted order.
    pub fn server_items(&self) -> impl Iterator<Item = &Server> {
        self.servers.values()
    }
    /// Iterate all channel entries in id-sorted order.
    pub fn channel_items(&self) -> impl Iterator<Item = &Channel> {
        self.channels.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.servers.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.address)].join("\t")
            ));
        }
        for e in self.channels.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.server_id), flat(&e.name)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, TeamspeakError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(TeamspeakError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || TeamspeakError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_server(Server {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        address: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_channel(Channel {
                        id: v[0].to_string(),
                        server_id: v[1].to_string(),
                        name: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let t = Teamspeak::new("Teamspeak");
        assert_eq!(t.name, "Teamspeak");
        assert_eq!(t.server_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut t = Teamspeak::new("Teamspeak");
        let server = Server {
            id: "s1".into(),
            name: "Gaming".into(),
            address: "ts.example.com".into(),
        };
        t.add_server(server).unwrap();
        assert_eq!(t.server_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut t = Teamspeak::new("Teamspeak");
        let server = Server {
            id: "x".into(),
            name: "".into(),
            address: "x".into(),
        };
        assert!(t.add_server(server).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut t = Teamspeak::new("Teamspeak");
        let server = Server {
            id: "x".into(),
            name: "X".into(),
            address: "x".into(),
        };
        t.add_server(server).unwrap();
        let server2 = Server {
            id: "x".into(),
            name: "X".into(),
            address: "x".into(),
        };
        assert!(t.add_server(server2).is_err());
    }
}
