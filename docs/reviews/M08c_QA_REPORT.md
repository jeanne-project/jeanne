# QA & Profiling Report — Jalon 08c : Sécurité RustSec, Conformité Clippy & Durcissement Renovate

STATUS: APPROUVÉ

- **Date d'audit** : 2026-12-20
- **Branche auditée** : `feat/m08c-ci-security-renovate-fix` (commit `8f5cb36`)
- **Spécification** : `docs/specs/08c_SPEC_CI_SECURITY_AND_RENOVATE_HARDENING.md`
- **Rédaction** : Lead Architect en consolidation de l'audit statique `qa-profiler` (sous-agent en lecture seule sans accès shell/écriture) et des exécutions dynamiques mesurées dans `.worktrees/m08c-fix`.

## Résultats des Tests & Benchmarks
| Test / Contrôle | Objectif | Seuil Spécifié | Résultat Mesuré | Statut |
| :--- | :--- | :--- | :--- | :--- |
| **SEC-01 (`cargo audit`)** | Scan des vulnérabilités de `Cargo.lock` (593 crates) | 0 vulnérabilité, 0 `unsound`, 0 `yanked` | **0 vulnérabilité, 0 `unsound`, 0 `yanked`** (11 CVEs, 2 `unsound` et 4 `yanked` corrigées ; `chrono` `RUSTSEC-2026-0543` conservé visible en warning unique autorisé) | ✅ Conforme |
| **DENY-01 (`cargo deny`)** | Licences, bans et sources | Exit 0 | **`bans ok, licenses ok, sources ok`** (exit 0) | ✅ Conforme |
| **LINT-01 (`fmt`, `clippy`, anti-panic)** | Conformité statique Rust & zéro `.unwrap()`/`.expect()` hors tests | 0 erreur, 0 warning manifeste | `cargo fmt --check` OK, `clippy -p jeanne-core -p jeanne-cli --all-targets -- -D warnings` OK (0 warning `thiserror`/`authors`), anti-panic OK | ✅ Conforme |
| **REN-01 (`just check-renovate` + CI)** | Validation stricte de `.github/renovate.json` (`renovate@42` CI & local) | Exit 0 | Compatible `renovate@42.99.0` (Node 22 CI) et `44+` (forme booléenne conservée jusqu'à Node 24) | ✅ Conforme |
| **REV-01 (`just pre-review` + Go)** | Suite complète de contrôles locaux | 0 erreur | **283 tests passés / 0 échec / 0 ignoré** (`jeanne-core` + `jeanne-cli`), 40 commandes IPC / 40 permissions / 17 TOML OK, build Vite OK (1,69 s), Go `vet`/`test` OK | ✅ Conforme |
| **Compatibilité `rusqlite 0.44` + `sqlite-vec 0.1.9`** | Suites `storage_m1_sqlite_vec_test` + `rag_hybrid_temporal_test` | 100 % succès | **8/8 + 77/77 tests passés** (0,28 s + 0,16 s) | ✅ Conforme |
| **CI-01 (PR GitHub Actions)** | Matrice multi-OS (`ubuntu-22.04`, `windows-latest`, `macos-latest`) + Clippy Rust 1.100 workspace complet | 100 % checks verts avant merge `main` | En attente d'ouverture/validation de la PR (prérequis avant fusion `main`) | ⏳ Pré-merge |

## Empreinte Mémoire (RSS) & Latences Mesurées (`qa_profiler_benchmark_test -- --nocapture`)
- **Masquage PII (100 itérations)** : P50 **254,87 µs**, P95 **270,57 µs**.
- **Streaming distant (510 tokens en 31,03 ms)** : RSS courant **17,55 Mo** / Pic `VmHWM` **17,55 Mo** (plafond < 150 Mo).
- **Recherche BM25 (100 itérations)** : P50 **450,70 µs**, P95 **519,67 µs**, Max **614,40 µs** (plafond < 15 ms).
- **Stress concurrence (66 lectures pendant rafale watcher)** : RSS courant **19,45 Mo** / Pic `VmHWM` **19,45 Mo** (plafond < 80 Mo).
- **RAG hybride (100 itérations)** : P50 **4,10 ms**, P95 **4,89 ms**, Max **5,60 ms** (plafond < 30 ms) — RSS courant **19,41 Mo** / Pic `VmHWM` **19,41 Mo** (plafond < 200 Mo).

## Observation Mineure
- `.github/renovate.json` conserve `dependencyDashboard` booléen + `dependencyDashboardTitle` pour compatibilité avec `renovate@42.99.0` sous Node 22 (`security.yml`). La migration vers l'objet `dependencyDashboard` sera réalisée lors de la montée vers Node 24 (PR `#30`).

## Critères DoD (Definition of Done)
- [x] `cargo audit` 100 % vert (0 vulnérabilité, 0 `unsound`, 0 `yanked`, `chrono` conservé visible).
- [x] `cargo deny check licenses bans sources` validé (`bans ok, licenses ok, sources ok`).
- [x] Adaptation propre à `rusqlite 0.44` (`ToSql` et `get_stats`) vérifiée sans régression fonctionnelle ni RSS/latence.
- [x] Configuration Renovate migrée, `ignorePaths` ajouté, cron redondant supprimé.
- [x] `just pre-review`, audit anti-panic et checks Go passés.
- [ ] `CI-01` : Exécution complète de la CI GitHub Actions sur la PR (`Fast Feedback CI`, `Security`, `Tauri v2 Matrix Build Check`) requise avant la fusion sur `main`.

**STATUS: APPROUVÉ**
