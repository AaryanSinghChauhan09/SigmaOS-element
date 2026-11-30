//! sigmaos-element — SigmaOS Matrix client config CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_element::{ElementConfig, MatrixRoom, validate_room_alias}`.
//! Config persists as JSON under `$XDG_STATE_HOME/sigmaos/element.json`.
//! Access tokens are never stored — `ELEMENT_TOKEN` env var only.

use sigmaos_element::{validate_room_alias, ElementConfig, MatrixRoom};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/element.json")
}

fn load() -> Option<ElementConfig> {
    let path = state_path();
    if !path.exists() {
        return None;
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<ElementConfig>(&t).ok())
}

fn save(cfg: &ElementConfig) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn need_cfg() -> Result<ElementConfig, String> {
    load()
        .ok_or_else(|| "no config — run: sigmaos-element init <server-url> <username>".to_string())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-element <command> [args]");
    eprintln!("commands:");
    eprintln!("  init <server-url> <username>   create config (https:// homeserver)");
    eprintln!("  show                          server, user, room count");
    eprintln!("  api-url                       Matrix client API base URL");
    eprintln!(
        "  room add <id> [alias] [enc]   add room (!id:server, optional #alias, 'enc' = encrypted)"
    );
    eprintln!("  room remove <id>");
    eprintln!("  rooms                         list rooms");
    eprintln!("  encrypted                     list encrypted rooms");
    eprintln!("  token                         check ELEMENT_TOKEN is set (never prints it)");
    eprintln!("  validate-alias <alias>        validate a #room:server alias");
    eprintln!("  path                          config file path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match (args[0].as_str(), args.get(1).map(String::as_str)) {
            ("init", Some(server)) => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-element init <server-url> <username>".into());
                }
                let cfg = ElementConfig::new(server, &args[2]).map_err(|e| e.to_string())?;
                save(&cfg)?;
                println!("config created for {} as {}", cfg.server_url, cfg.username);
            }
            ("show", _) => {
                let cfg = need_cfg()?;
                println!("server: {}", cfg.server_url);
                println!("username: {}", cfg.username);
                println!("rooms: {}", cfg.rooms.len());
            }
            ("api-url", _) => {
                let cfg = need_cfg()?;
                println!("{}", cfg.matrix_api_url());
            }
            ("room", Some("add")) => {
                if args.len() < 3 {
                    return Err("usage: sigmaos-element room add <id> [alias] [enc]".into());
                }
                let mut cfg = need_cfg()?;
                let alias = args
                    .get(3)
                    .filter(|a| !a.is_empty() && *a != "enc")
                    .cloned();
                if let Some(a) = &alias {
                    validate_room_alias(a).map_err(|e| e.to_string())?;
                }
                let encrypted = args.iter().any(|a| a == "enc" || a == "encrypted");
                let room = MatrixRoom {
                    id: args[2].clone(),
                    alias,
                    encrypted,
                };
                cfg.add_room(room).map_err(|e| e.to_string())?;
                save(&cfg)?;
                println!("room '{}' added", args[2]);
            }
            ("room", Some("remove")) => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-element room remove <id>".into());
                }
                let mut cfg = need_cfg()?;
                if cfg.rooms.remove(&args[2]).is_none() {
                    return Err(format!("room '{}' not found", args[2]));
                }
                save(&cfg)?;
                println!("room '{}' removed", args[2]);
            }
            ("rooms", _) => {
                let cfg = need_cfg()?;
                for r in cfg.rooms.values() {
                    println!(
                        "{} {} {}",
                        r.id,
                        r.alias.as_deref().unwrap_or("-"),
                        if r.encrypted { "[encrypted]" } else { "" }
                    );
                }
            }
            ("encrypted", _) => {
                let cfg = need_cfg()?;
                for r in cfg.encrypted_rooms() {
                    println!("{}", r.id);
                }
            }
            ("token", _) => match ElementConfig::access_token_from_env() {
                Some(_) => println!("ELEMENT_TOKEN is set"),
                None => println!("ELEMENT_TOKEN is NOT set"),
            },
            ("validate-alias", Some(alias)) => {
                validate_room_alias(alias).map_err(|e| e.to_string())?;
                println!("valid");
            }
            ("path", _) => println!("{}", state_path().display()),
            (other, _) => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-element: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
