# ZOLD Connect

Secure, temporary remote-shell access for devices you authorize.

> **Status: early development.** This repository is a scaffold, not a working remote-access service yet. Do not use it to expose a shell.

## Goal

Connect to a temporary Linux environment with:

```sh
zold connect
```

The design is independent from Zold-Kernel and targets Termux/Android, Linux, macOS, and Windows clients.

## Planned architecture

- **CLI (Rust):** device setup, GitHub sign-in, session creation, connection and disconnect.
- **Control plane:** validates GitHub identity and issues short-lived, single-session grants.
- **Relay:** outbound-only encrypted connections so the remote host does not need an inbound public SSH port.
- **SSH:** ephemeral per-session credentials; private keys remain on the client and are never uploaded.
- **Expiry/revocation:** short TTL, explicit disconnect, and automatic cleanup.

GitHub authentication proves account identity; it does not by itself provide network connectivity. The relay is a separate required component.

## Security principles

- Never request or store a user's GitHub password, personal access token, or SSH private key.
- Use GitHub OAuth Device Flow or another supported authorization flow; store tokens in the OS credential store where available.
- Bind every session to an authenticated account and an explicitly authorized device.
- Use one-time, short-lived session tickets and mutual authentication between relay peers.
- Keep relay traffic encrypted end-to-end; do not expose an unauthenticated shell.
- Log session metadata, never credentials or terminal contents.
- Revoke session credentials on disconnect and expiry.

## Android app (early UI prototype)\n\nThe Rust Android app lives in `apps/zold-connect-android`. GitHub Actions builds an Android APK for `arm64-v8a` and uploads it as the `zold-connect-android-apk` artifact when the workflow succeeds. The current screen includes the playful moving access button, but GitHub OAuth and remote shell access are not wired into the APK yet.\n\n## Workspace

- `crates/zold-connect-cli`: user-facing CLI.
- `crates/zold-connect-relay`: relay service scaffold.
- `crates/zold-connect-protocol`: versioned message types and boundary validation shared by the client and relay.

## GitHub Device Flow (early implementation)

The CLI includes an initial browser-based GitHub authorization command:

```sh
ZOLD_GITHUB_CLIENT_ID=your_oauth_app_client_id zold auth login
```

Create a GitHub OAuth App in your GitHub Developer Settings and enable **Device Flow** for it. The Client ID is public application configuration, not a password or token. Do not put an OAuth client secret in the CLI or repository. The command displays a short one-time code, waits for browser approval, verifies the account, and discards the access token without saving it.

This is identity verification only. It does not yet create a relay session or enable a remote shell. Persistent sign-in will be added only with an OS credential-store integration.

## Development

Requires a recent stable Rust toolchain.

```sh
cargo check --workspace
cargo run -p zold-connect-cli -- --help
```

## Roadmap

1. CLI skeleton and initial versioned protocol definitions (in progress).
2. GitHub identity verification and device authorization.
3. Session-ticket service with expiry and revocation.
4. Encrypted outbound relay transport.
5. Ephemeral SSH credential provisioning and secure cleanup.
6. Integration tests and platform packages.

## License

Not selected yet.
