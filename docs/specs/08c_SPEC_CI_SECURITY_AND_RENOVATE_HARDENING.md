# Spécification Technique : Sécurité RustSec, Conformité Clippy Rust 1.100 & Durcissement Renovate (08c_SPEC_CI_SECURITY_AND_RENOVATE_HARDENING.md)

Ce document formalise la spécification technique de la tranche `08c` visant à restaurer l'état 100 % vert de la CI sur `main` (audit `cargo-audit`, analyse statique `clippy` sous Rust 1.100.0, manifestes Cargo) et à éliminer les doublons et PRs parasites générés par Renovate.

---

## 1. Vue d'Ensemble & Objectifs

### 1.1 Contexte & Justification
1. **Vulnérabilités RustSec bloquantes (`cargo-audit`, run `49358891559`)** :
   - **11 vulnérabilités** actives dans `Cargo.lock` :
     - `cookie 0.18.2` (`RUSTSEC-2026-0594`)
     - `libsqlite3-sys 0.30.1` via `rusqlite 0.32.1` (`RUSTSEC-2026-0459` / CVE-2026-119375, corrigé dans `>= 0.39.0` / SQLite 3.54.0+)
     - `quinn-proto 0.11.18` (`RUSTSEC-2026-0523`, `RUSTSEC-2026-0524`)
     - `quinn-udp 0.5.15` (`RUSTSEC-2026-0538`)
     - `rustls-webpki 0.103.15` (`RUSTSEC-2026-0382`)
     - `serde_json 1.0.151` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`)
     - `url 2.5.8` (`RUSTSEC-2026-0592`)
     - `webpki-roots 1.0.9` (`RUSTSEC-2026-0381`)
   - **2 avertissements `unsound`** : `rustix 1.1.4` (`RUSTSEC-2026-0486`) et `tokio 1.53.1` (`RUSTSEC-2026-0386`).
   - **4 crates `yanked`** : `pin-project-lite 0.2.17`, `serde 1.0.229`, `serde_core 1.0.229`, `serde_derive 1.0.229`.
   - **2 avertissements `unmaintained` transitifs amont** supplémentaires : `unic-char-property` (`RUSTSEC-2025-0081`, transitif via `unic-ucd-ident`/`tauri`) et `proc-macro-error` (`RUSTSEC-2024-0370`, transitif via `gtk3-macros`/`glib-macros`).
   - L'avertissement `chrono` (`RUSTSEC-2026-0543`) reste volontairement non ignoré afin de maintenir la visibilité de cette dette technique directe (migration future vers `jiff`).
2. **Échec `clippy` sous Rust 1.100.0 (`-D warnings`) & warnings de manifestes Cargo** :
   - Erreur bloquante `clippy::needless_bool` dans `crates/core/src/local_llm.rs` (lignes 1116–1119).
   - 2 warnings dans le `Cargo.toml` racine : `unused workspace dependency 'thiserror'` et `unused field 'authors' in 'workspace.package'`.
   - `rust-version = "1.85.0"` est volontairement conservé afin d'éviter l'activation de `clippy::collapsible_if` sur les `if let` imbriqués de `apps/desktop/src-tauri/src/lib.rs`.
3. **Duplication & pollution Renovate (Issues `#7` & `#8`, 16 PRs parasites)** :
   - Double exécution simultanée de l'application GitHub Mend Renovate (`app/renovate` → Issue `#7`) et du cron `.github/workflows/renovate.yml` (`app/github-actions` → Issue `#8` en doublon).
   - Absence de `ignorePaths` pour `.agent/**`, `.agents/**` et `.worktrees/**` dans `.github/renovate.json`, provoquant 16 PRs parasites ciblant `.agent/skills/rust-skills/`.
   - Dépréciation de schéma signalée par `renovate-config-validator` (`dependencyDashboard` + `dependencyDashboardTitle` à migrer vers l'objet `dependencyDashboard`).

### 1.2 Objectifs de la Tranche
1. Monter `rusqlite` de `0.32` vers `0.44` (`features = ["bundled"]`, compatible `sqlite-vec 0.1.9`) et mettre à jour de manière ciblée `Cargo.lock` pour éradiquer les 11 vulnérabilités, les 2 `unsound` et les 4 `yanked`.
2. Aligner `crates/core/Cargo.toml`, `crates/cli/Cargo.toml` et `apps/desktop/src-tauri/Cargo.toml` sur les dépendances et métadonnées du workspace (`authors.workspace = true`, `thiserror`, `serde`, `serde_json`, `tokio`).
3. Corriger `clippy::needless_bool` dans `crates/core/src/local_llm.rs`.
4. Documenter les 2 `unmaintained` transitifs amont dans `.cargo/audit.toml` sans masquer `chrono`.
5. Ajouter `ignorePaths` dans `.github/renovate.json` (en conservant la forme booléenne de `dependencyDashboard` compatible `renovate@42.99.0` sous Node 22 en CI jusqu'à la migration Node 24), désactiver le `schedule` redondant de `.github/workflows/renovate.yml`, et aligner `docs/06_CI_CD_AND_METRICS.md`.

---

## 2. Contrats d'Interface & Modifications

### 2.1 Code & Manifestes Rust
- `crates/core/src/local_llm.rs` : simplification du prédicat de filtrage en `!(m.role == last_user.role && m.content == last_user.content)`.
- `crates/core/Cargo.toml` : `authors.workspace = true`, `rusqlite = { version = "0.44", features = ["bundled"] }`, `thiserror.workspace = true`, `serde.workspace = true`, `serde_json.workspace = true`, `tokio.workspace = true`.
- `crates/cli/Cargo.toml` & `apps/desktop/src-tauri/Cargo.toml` : ajout de `authors.workspace = true`.
- `Cargo.lock` : mise à jour ciblée via `cargo update -p ...` sur les crates vulnérables, unsound ou yanked uniquement.
- `.cargo/audit.toml` : ajout de `RUSTSEC-2025-0081` (`unic-char-property`) et `RUSTSEC-2024-0370` (`proc-macro-error`).

### 2.2 Gouvernance Renovate & Documentation
- `.github/renovate.json` :
  - `"dependencyDashboard": true` et `"dependencyDashboardTitle": "Renovate Dependency Dashboard"` conservés pour compatibilité stricte avec `renovate@42.99.0` (Node 22 dans `security.yml`). La migration vers la forme objet attendra le passage CI à Node 24.
  - `"ignorePaths": ["**/node_modules/**", "**/target/**", ".agent/**", ".agents/**", ".worktrees/**"]`.
- `.github/workflows/renovate.yml` : conservation du seul déclencheur `workflow_dispatch:` (suppression de `schedule:`).
- `docs/06_CI_CD_AND_METRICS.md` : mise à jour des sections §2.5 et §4 pour refléter l'exécuteur planifié unique (Mend Renovate GitHub App) et `ignorePaths`.

---

## 3. Matrice de Tests & Critères d'Acceptation

| ID | Test / Contrôle | Description | Comportement Attendu |
| :--- | :--- | :--- | :--- |
| **SEC-01** | `cargo audit` | Audit des vulnérabilités de `Cargo.lock` | Code retour 0 : 0 vulnérabilité, 0 `unsound`, 0 `yanked` (`chrono` conservé visible en warning) |
| **LINT-01** | `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --check` + anti-panic | Conformité Rust 1.100.0, zéro panic et zéro warning manifeste | 0 erreur, 0 warning manifeste (`unused thiserror`/`authors`), 0 `.unwrap()`/`.expect()` hors tests |
| **REN-01** | `just check-renovate` + CI `Renovate Config Validation` | Validation stricte de `.github/renovate.json` (`renovate@42` CI & local) | Code retour 0 (compatibilité double version ; migration objet différée à Node 24) |
| **DENY-01** | `cargo deny check licenses bans sources` | Conformité licences/bans/sources | Code retour 0 (`bans ok, licenses ok, sources ok`) |
| **REV-01** | `just pre-review` + `go vet`/`go test` | Chaîne de qualité locale complète (inclut compatibilité `rusqlite 0.44` + `sqlite-vec 0.1.9`) | Tous tests unitaires, d'intégration et build UI 100 % verts |
| **CI-01** | PR GitHub Actions (`Fast Feedback CI`, `Security`, `Tauri v2 Matrix Build Check`) | Validation multi-OS complète (`ubuntu-22.04`, `windows-latest`, `macos-latest`) | 100 % des checks verts avant fusion sur `main` |
