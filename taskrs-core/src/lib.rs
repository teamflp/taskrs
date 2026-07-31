//! Bibliothèque cœur de `taskrs` : gestion d'une liste de tâches.
//!
//! `taskrs-core` regroupe la logique métier de `taskrs`, indépendamment de
//! toute interface (API web, CLI...). Voir le livre *Apprendre à programmer
//! en Rust*, chapitres « Projet fil rouge complet », « Modules et
//! organisation du code » et « Gestion d'erreurs avancée avec thiserror et
//! anyhow », pour la démarche complète de construction de ce crate.
//!
//! # Exemple
//! ```
//! use taskrs_core::GestionnaireTaches;
//!
//! let mut gestionnaire = GestionnaireTaches::new();
//! let id = gestionnaire.ajouter("Apprendre Rust", 3).unwrap();
//! assert!(gestionnaire.terminer(id).is_ok());
//! ```

mod gestionnaire;
mod tache;

pub use gestionnaire::GestionnaireTaches;
pub use tache::{Tache, TacheError};
