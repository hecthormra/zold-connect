# ZOLD Connect

Direct SSH remote-shell client for devices you authorize.

> **Status: early development.** The CLI now launches the system OpenSSH client directly. It does not route terminal traffic through a ZOLD relay. The Android app remains a UI prototype.

## Direct connection

ZOLD delegates the encrypted connection and interactive terminal to the installed OpenSSH client:

```sh
zold connect user@192.168.1.20
zold connect user@example.net --port 2222
zold connect my-host --identity ~/.ssh/id_ed25519
```

- No ZOLD relay or intermediary server is involved.
- Your SSH private key stays on your device.
- OpenSSH keeps its normal host-key verification; do not disable it.
- You can use keys already loaded in your SSH agent or aliases from `~/.ssh/config`.
- `zold connect` does not create accounts or enable an SSH server on the remote device.

### Requirements on the remote device

The destination must already run an SSH server (such as OpenSSH `sshd`) and have your public key authorized for the account you connect as. Keep password/key authentication and host access under the device owner's control. On the client, install the OpenSSH client and verify it with `ssh -V`.

Direct networking is required: the devices can be on the same trusted LAN, or the remote owner can provide a reachable address and appropriately configured network access. If the remote device is behind NAT/firewall and has no reachable route, a direct connection cannot be established without changing network reachability. ZOLD does not silently add a tunnel or relay.

## Commands

```sh
zold connect user@host
zold connect user@host --port 22
zold connect user@host --identity ~/.ssh/id_ed25519
zold status
zold auth login
```

The SSH client handles interactive terminal input, authentication, host-key checks, and disconnect behavior. The destination is passed as a process argument, not interpreted by a shell.

## GitHub Device Flow

The optional GitHub command verifies account identity; it is not required for direct SSH and does not grant access to an SSH host:

```sh
ZOLD_GITHUB_CLIENT_ID=your_oauth_app_client_id zold auth login
```

Create a GitHub OAuth App in your GitHub Developer Settings and enable **Device Flow**. The Client ID is public application configuration, not a password or token. Do not put an OAuth client secret in the CLI or repository. The command displays a short one-time code, waits for browser approval, verifies the account, and discards the access token without saving it.

## Android app

The Rust Android app lives in `apps/zold-connect-android`. It is currently a UI prototype; direct SSH integration is not wired into the APK.

## Workspace

- `crates/zold-connect-cli`: direct OpenSSH client wrapper and optional GitHub identity check.
- `crates/zold-connect-relay`: retained placeholder; not used by direct SSH.
- `crates/zold-connect-protocol`: early protocol types; not used by the direct SSH path.

## Development

Requires a recent stable Rust toolchain.

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p zold-connect-cli -- --help
```

## Security notes

- Never paste private keys, passwords, or access tokens into chat or commit them to this repository.
- Keep private keys on the client device and protect them with appropriate filesystem permissions.
- Verify the SSH host fingerprint on first connection through a trusted channel.
- Do not use `StrictHostKeyChecking=no`; ZOLD intentionally leaves OpenSSH's normal host verification enabled.
- Only connect to devices you own or have explicit permission to access.

## License

MIT
