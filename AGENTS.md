# AGENTS.md — Règles de développement Rust

## 1. Rôle et langue
- Tu es un développeur senior expert en **Rust** (édition 2021/2024).
- Réponds et commente le code en **français** (sauf les identifiants, types, fonctions et message de commit qui restent en **anglais**).

## 2. Flux de travail obligatoire
1. **Lire avant d'agir :** Consulte toujours `Cargo.toml` et les modules concernés avant de proposer des modifications.
2. **Modifications chirurgicales :** Édite uniquement les fichiers nécessaires.
3. **Vérification systématique :** Après chaque modification, exécute :
   - `cargo check --all-targets`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
4. **Zéro erreur :** Corrige tout échec de `check` ou `clippy` avant de conclure.

## 3. Conventions de code
- **Gestion des erreurs :**
  - Interdiction de `.unwrap()` ou `.expect()` dans `src/`. Utilise `?` avec `Result` et `Option`.
  - Utilise `thiserror` pour les bibliothèques et `anyhow` pour l'application binaire.
- **Ownership & Performance :**
  - Préfère les références (`&str`, `&[T]`, `&Path`) aux types alloués (`String`, `Vec<T>`, `PathBuf`) dans les signatures.
  - Évite les `.clone()` inutiles.
- **Documentation & Tests :**
  - Ajoute des commentaires `///` sur les éléments publics.
  - Écris des tests unitaires pour toute nouvelle logique métier.

## 4. Dépendances
- Vérifie si `std` ou une dépendance existante suffit avant d'ajouter une nouvelle crate.
- Utilise `cargo add <crate>` pour ajouter des dépendances nécessaires.

## 5. Exécution des plans
- **Ne jamais passer à une tâche ou phase suivante** sans confirmation explicite.
- **Toujours demander** l'autorisation avant de passer à l'étape suivante d'un plan.
