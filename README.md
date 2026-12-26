# Supra HR

Native Windows desktop HR application foundation built with Rust, Slint, and SQLite.

## Build

Install the stable Rust toolchain and build with:

```powershell
cargo build --workspace --release
```

Launch the app with `cargo run -p supra-app`. The SQLite database is created under the current user's local application data directory. The GitHub Actions workflow builds and uploads a portable `x86_64-pc-windows-msvc` release artifact.

## Current implementation

- Bilingual English and Arabic dashboard shell with runtime direction switch.
- SQLite WAL database initialization, employee table, and audit log foundation.
- Exact integer IQD type with overflow-safe arithmetic and cash rounding.
- Windows x64 GitHub Actions release build.

The attached blueprint describes a larger phased product. Payroll workflows, employee forms, reports, authentication/RBAC, and installer packaging remain follow-on implementation work.
