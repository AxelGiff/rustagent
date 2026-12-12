# Tests, CI et Releases

## Raccourcis locaux (`Makefile`)

| Commande | Action |
| --- | --- |
| `make build` | Compilation en mode debug (`cargo build`). |
| `make run` | Compiler et lancer l'application (`cargo run`). |
| `make test` | Exécuter l'ensemble des tests unitaires et d'intégration (`cargo test`). |
| `make lint` | Lancer `cargo clippy` en traitant les avertissements comme des erreurs. |
| `make fmt` | Formater le code avec `cargo fmt`. |
| `make check` | Enchaîner `fmt-check` + `lint` + `test` (équivalent à la CI). |
| `make release` | Générer le binaire optimisé (`cargo build --release`). |

---

## Intégration continue (`.github/workflows/ci.yml`)

À chaque `push` sur `main`/`master` et sur chaque *pull request*, GitHub Actions exécute :
1. `cargo fmt --all -- --check`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo build --all-features` et `cargo test --all-features`

---

## Packaging et Releases (`.github/workflows/release.yml`)

Le workflow `Release` s'exécute manuellement (`workflow_dispatch`) ou automatiquement lorsqu'un tag `v*` est poussé (par exemple `v1.0.0`). Il compile sur les trois plateformes natives et publie la GitHub Release :

| Plateforme | Outil | Fichier publié |
| --- | --- | --- |
| **Windows** | `cargo build --release` | `rust-agent.exe` (exécutable portable) |
| **macOS** | `cargo-bundle` + `hdiutil` | `Rust-Agent.dmg` (contenant `Rust Agent.app`) |
| **Linux** | `cargo-deb` | Paquet `.deb` |

---

## Prévisualiser cette documentation en local

Pour tester les modifications de `docs/` sur votre machine avec rechargement à chaud :

```bash
cargo install mdbook
mdbook serve docs --open
```

La documentation est ensuite accessible localement sur `http://localhost:3000`. Toute modification poussée dans `docs/` sur `main` est automatiquement reconstruite et déployée sur GitHub Pages par `.github/workflows/docs.yml`.
