# SigmaOS-element

Element/Matrix client config manager (rooms, servers, env-var tokens) in Rust for SigmaOS.

## Testing

```bash
cargo test
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **tools** repositories:

- [SigmaOS-blender](../SigmaOS-blender/README.md) — Blender project/file manager, reads .blend file metadata (magic bytes, version)
- [SigmaOS-cline](../SigmaOS-cline/README.md) — AI-powered code editor integration for SigmaOS
- [SigmaOS-codexcli](../SigmaOS-codexcli/README.md) — OpenAI Codex CLI integration for SigmaOS
- [SigmaOS-crewai](../SigmaOS-crewai/README.md) — CrewAI multi-agent orchestration for SigmaOS
- [SigmaOS-cryptomator](../SigmaOS-cryptomator/README.md) — Cryptomator vault management for SigmaOS

## Commands

```sh
usage: sigmaos-element <command> [args]
commands:
  init <server-url> <username>   create config (https:// homeserver)
  show                          server, user, room count
  api-url                       Matrix client API base URL
  room add <id> [alias] [enc]   add room (!id:server, optional #alias, 'enc' = encrypted)
  room remove <id>
  rooms                         list rooms
  encrypted                     list encrypted rooms
  token                         check ELEMENT_TOKEN is set (never prints it)
  validate-alias <alias>        validate a #room:server alias
  path                          config file path
```
