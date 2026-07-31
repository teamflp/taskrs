# taskrs

`taskrs` est le projet fil rouge du livre **Apprendre à programmer en Rust — Édition enrichie**, de Paterne Guélablé Gnonzion. Ce dépôt contient le code source réel, complet et prêt à compiler du projet construit chapitre après chapitre dans le livre : un gestionnaire de tâches sous la forme d'un *workspace* Cargo à trois crates.

Il consolide en un seul état final cohérent toutes les étapes présentées séparément dans le livre (structures et erreurs, modules, thiserror, Tokio/Axum, sqlx, clap) : là où chaque chapitre isole une notion à la fois pour rester pédagogique, ce dépôt assemble la version définitive, celle que vous obtiendriez en appliquant toutes les étapes du livre les unes à la suite des autres.

## Structure

```text
taskrs/
├── Cargo.toml              (workspace)
├── taskrs-core/             bibliothèque : logique métier, testée et benchmarkée
│   ├── src/
│   │   ├── lib.rs
│   │   ├── tache.rs
│   │   └── gestionnaire.rs
│   ├── tests/
│   │   └── integration.rs
│   └── benches/
│       └── recherche.rs
├── taskrs-api/               API web Axum, persistée avec sqlx/SQLite
│   └── src/main.rs
├── taskrs-cli/               CLI clap, au-dessus de taskrs-core
│   └── src/main.rs
└── .github/workflows/ci.yml  build + test + clippy + fmt + bench --no-run, à chaque push
```

## Prérequis

- [Rust](https://www.rust-lang.org/tools/install) (édition 2021, toolchain stable récente)

## Commandes utiles

Depuis la racine du dépôt :

```bash
# Formater tout le workspace
cargo fmt

# Analyser tout le workspace avec Clippy (aucun warning toléré)
cargo clippy --workspace --all-targets -- -D warnings

# Lancer tous les tests (unitaires, d'intégration, de documentation)
cargo test --workspace

# Lancer les benchmarks Criterion de taskrs-core
cargo bench --package taskrs-core

# Démarrer l'API (écoute sur http://127.0.0.1:3000, crée taskrs.db si besoin)
cargo run --package taskrs-api

# Utiliser le CLI
cargo run --package taskrs-cli -- ajouter "Terminer ce livre" --priorite 5
cargo run --package taskrs-cli -- lister --en-cours
cargo run --package taskrs-cli -- terminer 1
```

Une fois l'API démarrée :

```bash
curl -X POST http://127.0.0.1:3000/taches \
  -H "Content-Type: application/json" \
  -d '{"titre": "Terminer ce livre", "priorite": 5}'

curl http://127.0.0.1:3000/taches
curl http://127.0.0.1:3000/taches/1
curl -X POST http://127.0.0.1:3000/taches/1/terminer
```

## Note sur la persistance du CLI

`taskrs-cli` recrée un gestionnaire de tâches vide à chaque exécution (voir le chapitre « Créer un CLI avec clap ») : ce n'est pas encore la même base de données que `taskrs-api`. Les unifier autour du même fichier `taskrs.db` est une extension naturelle laissée en exercice (chapitre « Persistance des données avec sqlx », section « Pour aller plus loin »).

## Intégration continue

Chaque `push` et chaque *pull request* déclenchent une CI GitHub Actions (`.github/workflows/ci.yml`) qui exécute `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt -- --check` et une vérification de compilation des benchmarks sur l'ensemble du workspace. C'est cette CI qui constitue la validation de compilation « en continu » de ce projet, y compris pour ses évolutions futures.

## Rapport avec le livre

Ce dépôt est la référence de code du livre. Les extraits présentés dans les chapitres du livre en sont directement issus (ou en sont des versions simplifiées, pédagogiquement isolées d'une seule notion à la fois) ; ce dépôt, lui, doit toujours rester dans un état qui compile, passe ses tests et satisfait Clippy — la CI le garantit à chaque changement.

## Licence

MIT — voir [LICENSE](./LICENSE).
