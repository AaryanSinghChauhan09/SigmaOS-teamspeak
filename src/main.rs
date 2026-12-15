#![forbid(unsafe_code)]
//! sigmaos-teamspeak — CLI over the Teamspeak entity store.
//!
//! Commands per entity (server (Server), channel (Channel)):
//!   <entity> add <id> [field ...] | list | get <id> | count
//!   stats
//!
//! Store: `--store PATH`, `$SIGMAOS_TEAMSPEAK_STORE`, else
//! `$XDG_STATE_HOME/sigmaos/teamspeak.db`.

use sigmaos_teamspeak::{Channel, Server, Teamspeak};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-teamspeak: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-teamspeak [--store PATH] <command>\n\
         \n\
         commands:\n         \x20 server add <id> [fields...] | list | get <id> | count\n\
         \x20 channel add <id> [fields...] | list | get <id> | count\n\
\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_TEAMSPEAK_STORE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/teamspeak.db"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/teamspeak.db"))
        })
        .unwrap_or_else(|| PathBuf::from("teamspeak.db"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--store requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn arg_at(args: &[String], i: usize) -> &str {
    args.get(i).map(String::as_str).unwrap_or("")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut mgr = match Teamspeak::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "server" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                if let Err(err) = mgr.add_server(Server {
                    id: arg_at(rest, 1).to_string(),
                    name: arg_at(rest, 2).to_string(),
                    address: arg_at(rest, 3).to_string(),
                }) {
                    return fail(err);
                }
                dirty = true;
            }
            Some("list") => {
                for item in mgr.server_items() {
                    println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.address.as_str()].join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_server(id) {
                    Some(item) => println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.address.as_str()].join("\t")
                    ),
                    None => return fail("no server {id:?}"),
                }
            }
            Some("count") => println!("{}", mgr.server_items().count()),
            _ => usage(),
        },
        "channel" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                mgr.add_channel(Channel {
                    id: arg_at(rest, 1).to_string(),
                    server_id: arg_at(rest, 2).to_string(),
                    name: arg_at(rest, 3).to_string(),
                });
                dirty = true;
            }
            Some("list") => {
                for item in mgr.channel_items() {
                    println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.server_id.as_str(),
                            item.name.as_str()
                        ]
                        .join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_channel(id) {
                    Some(item) => println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.server_id.as_str(),
                            item.name.as_str()
                        ]
                        .join("\t")
                    ),
                    None => return fail("no channel {id:?}"),
                }
            }
            Some("count") => println!("{}", mgr.channel_items().count()),
            _ => usage(),
        },
        "stats" => {
            println!("server: {}", mgr.server_items().count());
            println!("channel: {}", mgr.channel_items().count());
        }
        _ => usage(),
    }

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
